//! Settings → Permissions: the macOS privacy permissions ProBS uses, with a
//! button to ask for each. The M0-16 exit test uses it to check that an update
//! keeps them.

use egui::RichText;
use probs_platform_macos::permissions::{self, Permission, Status};

use crate::fonts;
use crate::theme::palette;

pub(crate) fn section(ui: &mut egui::Ui) {
    ui.label(RichText::new("Permissions").font(fonts::semibold(15.0)));
    ui.add_space(4.0);
    // Outside a bundle (cargo run) macOS would attribute the request to the
    // terminal, or stop the process for lacking a usage description.
    let in_bundle = probs_updater::install::current_bundle().is_some();
    egui::Grid::new("probs.permissions")
        .num_columns(3)
        .spacing([16.0, 6.0])
        .show(ui, |ui| {
            for permission in Permission::ALL {
                let status = permissions::status(permission);
                ui.label(permission.label());
                let (text, color) = match status {
                    Status::Granted => ("Allowed", palette::PREVIEW),
                    Status::NotDetermined => ("Not asked yet", palette::TEXT_DIM),
                    Status::Denied => ("Not allowed", palette::WARN),
                    Status::Restricted => ("Blocked by a profile", palette::WARN),
                };
                ui.label(RichText::new(text).color(color));
                match status {
                    Status::NotDetermined if in_bundle => {
                        if ui.button("Ask").clicked() {
                            permissions::request(permission);
                        }
                    }
                    Status::Denied if permission == Permission::ScreenRecording && in_bundle => {
                        // Never asked and refused look the same here: asking
                        // adds ProBS to the list in System Settings.
                        ui.horizontal(|ui| {
                            if ui.button("Ask").clicked() {
                                permissions::request(permission);
                            }
                            if ui.button("Open System Settings").clicked() {
                                permissions::open_settings(permission);
                            }
                        });
                    }
                    Status::Denied | Status::Restricted => {
                        if ui.button("Open System Settings").clicked() {
                            permissions::open_settings(permission);
                        }
                    }
                    _ => {
                        ui.label("");
                    }
                }
                ui.end_row();
            }
        });
    ui.label(
        RichText::new(
            "Permissions belong to the app's signature, so updates keep them. Changes in \
             System Settings may need a restart of ProBS.",
        )
        .small()
        .color(palette::TEXT_DIM),
    );
}
