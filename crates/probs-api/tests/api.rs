//! Drives the engine over HTTP and WebSocket (M1-12).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::net::SocketAddr;

use futures_util::{SinkExt, StreamExt};
use probs_api::{ApiConfig, ApiServer};
use probs_core::model::Project;
use probs_core::{Engine, EngineConfig};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;

fn start(token: Option<&str>) -> (Engine, ApiServer) {
    let engine = Engine::start(Project::default(), None, EngineConfig::default());
    let config = ApiConfig {
        bind: SocketAddr::from(([127, 0, 0, 1], 0)),
        token: token.map(str::to_owned),
    };
    let server = ApiServer::start(engine.handle(), config).expect("binds");
    (engine, server)
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into()
}

fn post(addr: SocketAddr, path: &str, body: &Value) -> (u16, Value) {
    let mut response = agent()
        .post(&format!("http://{addr}{path}"))
        .send_json(body)
        .unwrap();
    let status = response.status().as_u16();
    (status, response.body_mut().read_json().unwrap())
}

#[test]
fn rest_commands_change_the_state() {
    let (_engine, server) = start(None);
    let addr = server.addr();
    let (status, reply) = post(
        addr,
        "/api/v1/command",
        &json!({"type": "screen.create", "name": "Wall"}),
    );
    assert_eq!(status, 200, "{reply}");
    assert!(reply["created"].is_string());
    post(
        addr,
        "/api/v1/command",
        &json!({"type": "scene.create", "name": "Welcome"}),
    );

    let (status, _) = post(addr, "/api/v1/scenes/welcome/take", &json!({}));
    assert_eq!(status, 200);
    let state: Value = agent()
        .get(&format!("http://{addr}/api/v1/state"))
        .call()
        .unwrap()
        .body_mut()
        .read_json()
        .unwrap();
    let screen_id = state["project"]["screens"][0]["id"].as_str().unwrap();
    let scene_id = state["project"]["scenes"][0]["id"].as_str().unwrap();
    assert_eq!(
        state["live"]["screens"][screen_id]["program"],
        json!(scene_id)
    );

    let (status, reply) = post(addr, "/api/v1/scenes/nope/take", &json!({}));
    assert_eq!(status, 404);
    assert_eq!(reply["message"], "no scene matches \"nope\"");
    let (status, _) = post(addr, "/api/v1/command", &json!({"type": "no.such"}));
    assert_eq!(status, 400);
}

#[test]
fn the_token_is_enforced() {
    let (_engine, server) = start(Some("s3cret"));
    let url = format!("http://{}/api/v1/state", server.addr());
    assert_eq!(agent().get(&url).call().unwrap().status().as_u16(), 401);
    let ok = agent()
        .get(&url)
        .header("Authorization", "Bearer s3cret")
        .call()
        .unwrap();
    assert_eq!(ok.status().as_u16(), 200);
}

#[test]
fn websocket_clients_get_events_and_acks() {
    // The server runs its own runtime, so start it outside the test's one.
    let (_engine, server) = start(None);
    let url = format!("ws://{}/api/v1/ws", server.addr());
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(websocket_session(url));
}

async fn websocket_session(url: String) {
    let (mut ws, _) = tokio_tungstenite::connect_async(url)
        .await
        .expect("connects");
    let mut next = async || -> Value {
        loop {
            match ws.next().await.expect("open").expect("message") {
                Message::Text(text) => return serde_json::from_str(&text).unwrap(),
                _ => continue,
            }
        }
    };
    assert_eq!(next().await["event"], "hello");
    drop(next);

    let request = json!({"id": 7, "command": {"type": "scene.create", "name": "Prayer"}});
    ws.send(Message::Text(request.to_string().into()))
        .await
        .unwrap();
    let mut seen_ack = false;
    let mut seen_event = false;
    while !(seen_ack && seen_event) {
        let Message::Text(text) = ws.next().await.unwrap().unwrap() else {
            continue;
        };
        let value: Value = serde_json::from_str(&text).unwrap();
        if value["id"] == 7 {
            assert_eq!(value["ok"], true);
            seen_ack = true;
        } else if value["event"] == "changed" {
            assert_eq!(value["command"], "scene.create");
            assert_eq!(value["origin"], "api");
            seen_event = true;
        }
    }
}
