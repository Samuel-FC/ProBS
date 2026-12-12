//! The winit application shell: event loop, the control window, menu wiring and
//! repaint scheduling.
//!
//! We use our own shell instead of eframe so that output windows and frame
//! pacing stay under our control (ADR-001).

use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::{Theme, Window, WindowId};

use crate::gpu::{Acquired, EguiFrame, EguiPainter, Gpu, WindowSurface};
use crate::menu::{AppMenu, MenuAction};
use crate::settings::Settings;
use crate::update::UpdateController;
use crate::{theme, ui};

/// Events sent into the event loop from other places (menu, egui, later the engine).
#[derive(Debug)]
pub(crate) enum UserEvent {
    /// A menu item was clicked.
    Menu(muda::MenuId),
    /// egui wants a repaint after this delay (possibly sent from another thread).
    Repaint(Duration),
}

/// Runs the app until the user quits.
pub(crate) fn run() -> Result<()> {
    let mut builder = EventLoop::<UserEvent>::with_user_event();
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::EventLoopBuilderExtMacOS as _;
        // We install our own menu bar (menu.rs).
        builder.with_default_menu(false);
    }
    let event_loop = builder.build().context("could not start the event loop")?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = App::new(event_loop.create_proxy());
    event_loop
        .run_app(&mut app)
        .context("the event loop failed")?;
    app.fatal.map_or(Ok(()), Err)
}

struct App {
    proxy: EventLoopProxy<UserEvent>,
    menu: Option<AppMenu>,
    window: Option<ControlWindow>,
    ui: ui::UiState,
    updates: UpdateController,
    /// When egui wants the next repaint, if it asked for one in the future.
    next_repaint: Option<Instant>,
    /// An error that stopped the app, returned from [`run`].
    fatal: Option<anyhow::Error>,
}

/// The main control window and everything needed to draw it.
struct ControlWindow {
    window: Arc<Window>,
    gpu: Gpu,
    surface: WindowSurface,
    painter: EguiPainter,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    info: ui::AppInfo,
}

impl App {
    fn new(proxy: EventLoopProxy<UserEvent>) -> Self {
        Self {
            proxy,
            menu: None,
            window: None,
            ui: ui::UiState::new(),
            updates: UpdateController::new(
                semver::Version::parse(probs_core::VERSION)
                    .unwrap_or_else(|_| semver::Version::new(0, 0, 0)),
                Settings::load(),
            ),
            next_repaint: None,
            fatal: None,
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: anyhow::Error) {
        self.fatal = Some(error);
        event_loop.exit();
    }

    fn schedule_repaint(&mut self, delay: Duration) {
        if delay.is_zero() {
            if let Some(window) = &self.window {
                window.window.request_redraw();
            }
        } else if let Some(at) = Instant::now().checked_add(delay) {
            // `Duration::MAX` means "no repaint needed" and overflows: skipped.
            self.next_repaint = Some(self.next_repaint.map_or(at, |next| next.min(at)));
        }
    }

    fn handle_menu(&mut self, event_loop: &ActiveEventLoop, action: MenuAction) {
        match action {
            MenuAction::About => self.ui.about_open = true,
            MenuAction::Settings => self.ui.settings_open = true,
            MenuAction::CheckForUpdates => self.updates.check_from_menu(),
            MenuAction::OpenWebsite => {
                if let Some(window) = &self.window {
                    window
                        .egui_ctx
                        .open_url(egui::OpenUrl::new_tab(ui::REPO_URL));
                }
            }
            MenuAction::RevealLogs => {
                crate::logging::reveal_in_file_manager(&crate::logging::logs_dir());
            }
            MenuAction::Quit => {
                event_loop.exit();
                return;
            }
        }
        self.schedule_repaint(Duration::ZERO);
    }

    fn redraw(&mut self) {
        let Some(w) = &mut self.window else { return };

        let raw_input = w.egui_state.take_egui_input(&w.window);
        let ui_state = &mut self.ui;
        let updates = &mut self.updates;
        let info = &w.info;
        let output = w
            .egui_ctx
            .run_ui(raw_input, |root| ui::show(root, ui_state, info, updates));
        w.egui_state
            .handle_platform_output(&w.window, output.platform_output);

        let primitives = w
            .egui_ctx
            .tessellate(output.shapes, output.pixels_per_point);
        let frame = EguiFrame {
            primitives: &primitives,
            textures: output.textures_delta,
            pixels_per_point: output.pixels_per_point,
        };

        match w.surface.acquire(&w.gpu) {
            Acquired::Frame(surface_texture) => {
                let view = surface_texture
                    .texture
                    .create_view(&wgpu::TextureViewDescriptor::default());
                w.painter
                    .paint(&w.gpu, Some((&view, w.surface.size_in_pixels())), frame);
                w.surface.present(&w.gpu, surface_texture);
            }
            Acquired::Retry => {
                // Keep the texture uploads, and draw again right away.
                w.painter.paint(&w.gpu, None, frame);
                w.window.request_redraw();
            }
            Acquired::Skip => w.painter.paint(&w.gpu, None, frame),
        }
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        // The menu must be installed after AppKit finished launching (menu.rs).
        if cause == StartCause::Init && self.menu.is_none() {
            match AppMenu::install(self.proxy.clone()) {
                Ok(menu) => self.menu = Some(menu),
                Err(err) => self.fail(event_loop, anyhow::Error::new(err).context("menu bar")),
            }
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        match ControlWindow::open(event_loop, self.proxy.clone()) {
            Ok(window) => {
                self.updates.attach(&window.egui_ctx);
                self.window = Some(window);
            }
            Err(err) => self.fail(event_loop, err),
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Menu(id) => {
                if let Some(action) = MenuAction::from_id(&id) {
                    self.handle_menu(event_loop, action);
                }
            }
            UserEvent::Repaint(delay) => self.schedule_repaint(delay),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if event == WindowEvent::RedrawRequested {
            // Not passed to egui: egui-winit answers it with "repaint", which
            // would request the next frame from every frame, forever.
            self.redraw();
            if self.updates.quit_requested {
                // Install & Restart: the new version starts once we have exited.
                event_loop.exit();
            }
            return;
        }
        let Some(w) = &mut self.window else { return };

        let response = w.egui_state.on_window_event(&w.window, &event);
        if response.repaint {
            w.window.request_redraw();
        }

        match event {
            // One window for now: closing it quits. Later this must ask for
            // confirmation while outputs are live.
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                w.surface.resize(&w.gpu, size);
                w.window.request_redraw();
            }
            _ => {}
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // Quit from the Dock ends the process right after this returns, without
        // returning from `run`, so everything that must happen on quit is here.
        self.updates.install_on_quit();
        crate::logging::shutdown();
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        match self.next_repaint {
            Some(at) if at <= Instant::now() => {
                self.next_repaint = None;
                if let Some(w) = &self.window {
                    w.window.request_redraw();
                }
                event_loop.set_control_flow(ControlFlow::Wait);
            }
            Some(at) => event_loop.set_control_flow(ControlFlow::WaitUntil(at)),
            None => event_loop.set_control_flow(ControlFlow::Wait),
        }
    }
}

impl ControlWindow {
    fn open(event_loop: &ActiveEventLoop, proxy: EventLoopProxy<UserEvent>) -> Result<Self> {
        let attributes = Window::default_attributes()
            .with_title("ProBS")
            .with_inner_size(LogicalSize::new(1440.0, 900.0))
            .with_min_inner_size(LogicalSize::new(960.0, 600.0))
            .with_theme(Some(Theme::Dark));
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .context("could not open the main window")?,
        );

        let (gpu, surface) = Gpu::for_window(Arc::clone(&window))?;
        let painter = EguiPainter::new(&gpu, surface.format());

        let egui_ctx = egui::Context::default();
        theme::apply(&egui_ctx);
        egui_ctx.set_request_repaint_callback(move |info| {
            // Fails only when the event loop has already exited.
            let _ = proxy.send_event(UserEvent::Repaint(info.delay));
        });

        let max_texture_side = usize::try_from(gpu.device.limits().max_texture_dimension_2d).ok();
        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            window.theme(),
            max_texture_side,
        );

        let info = ui::AppInfo {
            version: probs_core::VERSION,
            gpu: gpu.description(),
        };

        window.request_redraw();
        Ok(Self {
            window,
            gpu,
            surface,
            painter,
            egui_ctx,
            egui_state,
            info,
        })
    }
}
