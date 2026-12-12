//! The ProBS control API: REST and WebSocket on port 7070, OpenAPI docs, an
//! optional bearer token, mDNS (`_probs._tcp`), screen thumbnails and hosting of
//! the web remote.
//!
//! Depends only on `probs-core`. It sends the same `Command`s as the UI to the
//! engine through a channel and forwards engine `Event`s to WebSocket clients,
//! so anything the UI can do, the API can do.
//!
//! Implemented so far (M1-12): `GET /api/v1/state`, `POST /api/v1/command`,
//! `GET /api/v1/ws`, `GET /api/v1/schema/command`, the scene and transition
//! shortcuts, and the optional bearer token.
//!
//! Design: `docs/ARCHITECTURE.md` §11.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use probs_core::{Command, CommandError, EngineHandle, Event, Origin, Ref};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::{broadcast, oneshot};

/// The default port. 4455 is avoided because OBS WebSocket uses it.
pub const DEFAULT_PORT: u16 = 7070;

#[derive(Clone, Debug)]
pub struct ApiConfig {
    pub bind: SocketAddr,
    /// When set, every request needs `Authorization: Bearer <token>`
    /// (WebSocket clients may pass `?token=` instead).
    pub token: Option<String>,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            bind: SocketAddr::from(([0, 0, 0, 0], DEFAULT_PORT)),
            token: None,
        }
    }
}

#[derive(Clone)]
struct AppState {
    engine: EngineHandle,
    events: broadcast::Sender<Event>,
    token: Option<Arc<str>>,
}

/// A running API server; dropping it stops the server.
pub struct ApiServer {
    addr: SocketAddr,
    shutdown: Option<oneshot::Sender<()>>,
    stop_bridge: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl ApiServer {
    /// Binds and starts serving on a background runtime.
    pub fn start(engine: EngineHandle, config: ApiConfig) -> std::io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("probs-api")
            .enable_all()
            .build()?;
        let listener = runtime.block_on(tokio::net::TcpListener::bind(config.bind))?;
        let addr = listener.local_addr()?;

        // Engine events arrive on a crossbeam channel; one bridge thread
        // forwards them to every WebSocket client.
        let (events, _) = broadcast::channel(256);
        let stop_bridge = Arc::new(AtomicBool::new(false));
        let engine_events = engine.subscribe();
        let bridge_tx = events.clone();
        let bridge_stop = Arc::clone(&stop_bridge);
        std::thread::Builder::new()
            .name("probs-api-events".into())
            .spawn(move || {
                while !bridge_stop.load(Ordering::Relaxed) {
                    match engine_events.recv_timeout(Duration::from_millis(250)) {
                        Ok(event) => {
                            let _ = bridge_tx.send(event);
                        }
                        Err(crossbeam_channel::RecvTimeoutError::Timeout) => {}
                        Err(crossbeam_channel::RecvTimeoutError::Disconnected) => break,
                    }
                }
            })?;

        let state = AppState {
            engine,
            events,
            token: config.token.map(Arc::from),
        };
        let app = router(state);
        let (shutdown, stopped) = oneshot::channel::<()>();
        let thread = std::thread::Builder::new()
            .name("probs-api".into())
            .spawn(move || {
                runtime.block_on(async move {
                    let serve = axum::serve(listener, app).with_graceful_shutdown(async {
                        let _ = stopped.await;
                    });
                    if let Err(e) = serve.await {
                        tracing::warn!(error = %e, "the API server stopped");
                    }
                });
            })?;
        tracing::info!(%addr, "API listening");
        Ok(Self {
            addr,
            shutdown: Some(shutdown),
            stop_bridge,
            thread: Some(thread),
        })
    }

    /// The address actually bound (useful with port 0).
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }
}

impl Drop for ApiServer {
    fn drop(&mut self) {
        self.stop_bridge.store(true, Ordering::Relaxed);
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/v1/state", get(get_state))
        .route("/api/v1/command", post(post_command))
        .route("/api/v1/schema/command", get(command_schema))
        .route("/api/v1/scenes/{scene}/take", post(take_scene))
        .route("/api/v1/scenes/{scene}/cue", post(cue_scene))
        .route("/api/v1/transition", post(transition_all))
        .route("/api/v1/ws", get(websocket))
        .layer(middleware::from_fn_with_state(state.clone(), authorize))
        .with_state(state)
}

#[derive(Deserialize)]
struct TokenQuery {
    token: Option<String>,
}

async fn authorize(
    State(state): State<AppState>,
    Query(query): Query<TokenQuery>,
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Response {
    let Some(expected) = &state.token else {
        return next.run(request).await;
    };
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    let given = bearer.or(query.token.as_deref());
    if given.is_some_and(|g| constant_time_eq(g.as_bytes(), expected.as_bytes())) {
        next.run(request).await
    } else {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"ok": false, "error": "unauthorized", "message": "a valid bearer token is required"})),
        )
            .into_response()
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

async fn get_state(State(state): State<AppState>) -> Response {
    Json(&*state.engine.snapshot()).into_response()
}

async fn command_schema() -> Response {
    Json(schemars::schema_for!(Command)).into_response()
}

/// Runs a command on the engine without blocking the async runtime.
async fn run(state: &AppState, command: Command) -> Response {
    let engine = state.engine.clone();
    let result = tokio::task::spawn_blocking(move || engine.execute(command, Origin::Api)).await;
    match result {
        Ok(Ok(reply)) => {
            let mut body = json!({"ok": true});
            if let Some(created) = reply.created {
                body["created"] = Value::String(created);
            }
            Json(body).into_response()
        }
        Ok(Err(error)) => error_response(&error),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"ok": false, "error": "internal"})),
        )
            .into_response(),
    }
}

fn error_response(error: &CommandError) -> Response {
    let status = match error {
        CommandError::NotFound { .. } => StatusCode::NOT_FOUND,
        CommandError::Ambiguous { .. } => StatusCode::CONFLICT,
        CommandError::Invalid { .. } => StatusCode::UNPROCESSABLE_ENTITY,
    };
    let mut body = serde_json::to_value(error).unwrap_or_default();
    body["ok"] = Value::Bool(false);
    body["message"] = Value::String(error.to_string());
    (status, Json(body)).into_response()
}

async fn post_command(State(state): State<AppState>, body: axum::body::Bytes) -> Response {
    match serde_json::from_slice::<Command>(&body) {
        Ok(command) => run(&state, command).await,
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"ok": false, "error": "bad_command", "message": e.to_string()})),
        )
            .into_response(),
    }
}

#[derive(Deserialize, Default)]
struct ScreenQuery {
    screen: Option<String>,
}

async fn take_scene(
    State(state): State<AppState>,
    Path(scene): Path<String>,
    Query(q): Query<ScreenQuery>,
) -> Response {
    let command = Command::SceneTake {
        scene: Some(Ref(scene)),
        screen: q.screen.map(Ref),
    };
    run(&state, command).await
}

async fn cue_scene(
    State(state): State<AppState>,
    Path(scene): Path<String>,
    Query(q): Query<ScreenQuery>,
) -> Response {
    let command = Command::SceneCue {
        scene: Ref(scene),
        screen: q.screen.map(Ref),
    };
    run(&state, command).await
}

async fn transition_all(State(state): State<AppState>) -> Response {
    run(&state, Command::TransitionAll).await
}

async fn websocket(State(state): State<AppState>, upgrade: WebSocketUpgrade) -> Response {
    upgrade.on_upgrade(move |socket| client(socket, state))
}

/// A WebSocket client: receives every engine event, and may send
/// `{"id": …, "command": {…}}` to get `{"id": …, "ok": …}` back.
async fn client(socket: WebSocket, state: AppState) {
    let (mut sink, mut stream) = socket.split();
    let mut events = state.events.subscribe();
    let (replies, mut outgoing) = tokio::sync::mpsc::channel::<Value>(32);
    let hello = json!({"event": "hello", "revision": state.engine.snapshot().revision});
    if sink
        .send(Message::Text(hello.to_string().into()))
        .await
        .is_err()
    {
        return;
    }
    loop {
        tokio::select! {
            event = events.recv() => match event {
                Ok(event) => {
                    let text = serde_json::to_string(&event).unwrap_or_default();
                    if sink.send(Message::Text(text.into())).await.is_err() { break; }
                }
                Err(broadcast::error::RecvError::Lagged(missed)) => {
                    let lagged = json!({"event": "lagged", "missed": missed});
                    if sink.send(Message::Text(lagged.to_string().into())).await.is_err() { break; }
                }
                Err(broadcast::error::RecvError::Closed) => break,
            },
            reply = outgoing.recv() => {
                let Some(reply) = reply else { break };
                if sink.send(Message::Text(reply.to_string().into())).await.is_err() { break; }
            }
            message = stream.next() => match message {
                Some(Ok(Message::Text(text))) => {
                    let engine = state.engine.clone();
                    let replies = replies.clone();
                    tokio::spawn(async move {
                        let reply = ws_command(engine, &text).await;
                        let _ = replies.send(reply).await;
                    });
                }
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => {}
            },
        }
    }
}

async fn ws_command(engine: EngineHandle, text: &str) -> Value {
    #[derive(Deserialize)]
    struct Request {
        #[serde(default)]
        id: Value,
        command: Command,
    }
    let request: Request = match serde_json::from_str(text) {
        Ok(r) => r,
        Err(e) => {
            return json!({"ok": false, "error": "bad_command", "message": e.to_string()});
        }
    };
    let id = request.id;
    let result =
        tokio::task::spawn_blocking(move || engine.execute(request.command, Origin::Api)).await;
    match result {
        Ok(Ok(reply)) => json!({"id": id, "ok": true, "created": reply.created}),
        Ok(Err(error)) => {
            json!({"id": id, "ok": false, "message": error.to_string(), "error": error})
        }
        Err(_) => json!({"id": id, "ok": false, "error": "internal"}),
    }
}
