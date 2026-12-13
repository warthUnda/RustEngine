use eframe::egui;

use crate::editor::gui::crossBuild::studioBuildServer::{STUDIO_BUILD_ADDR, StudioBuildServer};

#[derive(Default)]
pub struct CrossBuildState {
    server: Option<StudioBuildServer>,
    last_error: Option<String>,
}

/// Renders the "Get Studio Build" button that opens/closes the localhost:8080 JSON receiver.
pub fn draw_cross_build_controls(
    ui: &mut egui::Ui,
    state: &mut CrossBuildState,
    is_playing: bool,
) {
    ui.separator();

    if let Some(server) = state.server.as_ref() {
        let stop_btn =
            egui::Button::new("Stop Studio Build (:8080)").fill(egui::Color32::from_rgb(165, 95, 55));
        if ui.add(stop_btn).clicked() {
            state.server = None;
            state.last_error = None;
            return;
        }
        let status = server.status();
        if let Some(err) = status.last_error {
            ui.colored_label(egui::Color32::from_rgb(235, 95, 95), err);
        } else {
            ui.colored_label(
                egui::Color32::from_rgb(110, 200, 255),
                format!(
                    "Listening {} ({} parts, {} syncs)",
                    server.local_addr(),
                    status.last_applied_count,
                    status.total_syncs
                ),
            );
        }
        return;
    }

    let get_btn = ui.add_enabled(!is_playing, egui::Button::new("Get Studio Build"));
    if get_btn.clicked() {
        match StudioBuildServer::start_default() {
            Ok(server) => {
                state.server = Some(server);
                state.last_error = None;
            }
            Err(err) => {
                state.last_error = Some(err);
            }
        }
    } else if let Some(err) = state.last_error.as_ref() {
        ui.colored_label(egui::Color32::from_rgb(235, 95, 95), err);
    } else {
        ui.weak(format!("Port {STUDIO_BUILD_ADDR}"));
    }
}
