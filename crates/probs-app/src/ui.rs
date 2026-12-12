//! The control window's egui UI.
//!
//! For now this is the app shell: a placeholder workspace, a status bar with the
//! version, and the About and Check for Updates dialogs. The operator UI (screen
//! columns, monitors, scene lists, docks) replaces the placeholder in M1.
//!
//! State here is view state only (which dialog is open). Project and live state
//! will come from the engine snapshot, and changes go out as commands.

use egui::{Align, Layout, Margin, RichText};

use crate::fonts;
use crate::theme::palette;

pub(crate) const REPO_URL: &str = "https://github.com/Samuel-FC/ProBS";
const RELEASES_URL: &str = "https://github.com/Samuel-FC/ProBS/releases";

/// Facts about this build and machine, shown in the UI.
pub(crate) struct AppInfo {
    pub(crate) version: &'static str,
    pub(crate) gpu: String,
}

/// The app icon (rendered from `packaging/icon/AppIcon.svg` by `cargo xtask icon`).
const ICON_PNG: &[u8] = include_bytes!("../assets/icon-256.png");

/// Which dialogs are open, plus textures the UI loads once.
#[derive(Default)]
pub(crate) struct UiState {
    pub(crate) about_open: bool,
    pub(crate) updates_open: bool,
    /// The app icon texture, loaded the first time it is shown.
    pub(crate) icon: Option<egui::TextureHandle>,
}

/// Draws one frame of the control window.
pub(crate) fn show(ui: &mut egui::Ui, state: &mut UiState, info: &AppInfo) {
    status_bar(ui, info);
    workspace(ui, info);

    if state.about_open {
        let icon = app_icon(ui.ctx(), &mut state.icon);
        state.about_open = about_dialog(ui.ctx(), info, icon.as_ref());
    }
    if state.updates_open {
        state.updates_open = updates_dialog(ui.ctx(), info);
    }
}

fn status_bar(ui: &mut egui::Ui, info: &AppInfo) {
    egui::Panel::bottom("status-bar")
        .resizable(false)
        .frame(
            egui::Frame::NONE
                .fill(palette::BG_APP)
                .inner_margin(Margin::symmetric(10, 4)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                status_dot(ui, palette::PREVIEW);
                ui.label(RichText::new("Ready").color(palette::TEXT_DIM).small());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("ProBS {}", info.version))
                            .color(palette::TEXT_DIM)
                            .font(fonts::mono(11.0)),
                    );
                    ui.label(RichText::new(&info.gpu).color(palette::TEXT_DIM).small());
                });
            });
        });
}

/// A small filled circle. Drawn rather than typed: the UI font has no "●".
fn status_dot(ui: &mut egui::Ui, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.5, color);
}

fn workspace(ui: &mut egui::Ui, info: &AppInfo) {
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(palette::BG_PANEL))
        .show(ui, |ui| {
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.add_space((ui.available_height() / 2.0 - 60.0).max(0.0));
                ui.label(RichText::new("ProBS").font(fonts::semibold(48.0)));
                ui.label(
                    RichText::new(format!("Version {}", info.version)).color(palette::TEXT_DIM),
                );
                ui.add_space(12.0);
                ui.label(
                    RichText::new(
                        "This is an early build. Screens, scenes and outputs arrive in the next milestones.",
                    )
                    .color(palette::TEXT_DIM),
                );
            });
        });
}

/// The app icon as a texture, decoded and uploaded on first use.
fn app_icon(
    ctx: &egui::Context,
    slot: &mut Option<egui::TextureHandle>,
) -> Option<egui::TextureHandle> {
    if slot.is_none() {
        *slot = decode_png(ICON_PNG)
            .map(|image| ctx.load_texture("probs.app-icon", image, egui::TextureOptions::LINEAR));
    }
    slot.clone()
}

/// Decodes an 8-bit RGBA PNG. Other formats return `None`.
fn decode_png(bytes: &[u8]) -> Option<egui::ColorImage> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut buffer).ok()?;
    if frame.color_type != png::ColorType::Rgba || frame.bit_depth != png::BitDepth::Eight {
        return None;
    }
    let size = [
        usize::try_from(frame.width).ok()?,
        usize::try_from(frame.height).ok()?,
    ];
    Some(egui::ColorImage::from_rgba_unmultiplied(
        size,
        buffer.get(..frame.buffer_size())?,
    ))
}

/// The About dialog. Returns whether it stays open.
fn about_dialog(ctx: &egui::Context, info: &AppInfo, icon: Option<&egui::TextureHandle>) -> bool {
    let mut keep_open = true;
    let response = egui::Modal::new(egui::Id::unique("probs.about")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.vertical_centered(|ui| {
            if let Some(icon) = icon {
                ui.add(egui::Image::new(icon).fit_to_exact_size(egui::vec2(96.0, 96.0)));
            }
            ui.label(RichText::new("ProBS").font(fonts::semibold(28.0)));
            ui.label(RichText::new(format!("Version {}", info.version)).color(palette::TEXT_DIM));
            ui.add_space(8.0);
            ui.label("Scenes, lyrics, Bible and multiple outputs for church services.");
            ui.add_space(8.0);
            ui.label(
                RichText::new(
                    "Licensed under GPL-3.0 with an exception for the DeckLink and NDI SDKs.",
                )
                .color(palette::TEXT_DIM)
                .small(),
            );
            ui.hyperlink_to("github.com/Samuel-FC/ProBS", REPO_URL);
            ui.add_space(4.0);
            ui.label(RichText::new(&info.gpu).color(palette::TEXT_DIM).small());
            ui.add_space(12.0);
            if ui.button("Close").clicked() {
                keep_open = false;
            }
        });
    });
    keep_open && !response.should_close()
}

/// The Check for Updates dialog. Until the updater exists (M0-12/M0-13) it
/// points to the releases page. Returns whether it stays open.
fn updates_dialog(ctx: &egui::Context, info: &AppInfo) -> bool {
    let mut keep_open = true;
    let response = egui::Modal::new(egui::Id::unique("probs.check-for-updates")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading("Check for Updates");
        ui.add_space(6.0);
        ui.label(format!("You are running ProBS {}.", info.version));
        ui.label(
            RichText::new("Automatic update checks are not available in this build yet.")
                .color(palette::TEXT_DIM),
        );
        ui.add_space(6.0);
        ui.hyperlink_to("Open the releases page", RELEASES_URL);
        ui.add_space(12.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("Close").clicked() {
                keep_open = false;
            }
        });
    });
    keep_open && !response.should_close()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_app_icon_decodes() {
        let icon = super::decode_png(super::ICON_PNG).expect("icon-256.png is an RGBA PNG");
        assert_eq!(icon.resolution(), [256, 256]);
    }
}
