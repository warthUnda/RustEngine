use eframe::egui;

use crate::{
    coreSystems::systems::renderer::Camera,
    editor::levelData::levelApplier,
};

pub fn draw_play_controls_bar(
    ui: &mut egui::Ui,
    is_playing: &mut bool,
    editor_camera: &mut Camera,
    play_camera: &mut Camera,
    width: u16,
    height: u16,
    tri_count: usize,
) {
    ui.horizontal_wrapped(|ui| {
        ui.heading("RustProject Editor");
        ui.separator();

        if *is_playing {
            let stop_btn = egui::Button::new("■ Stop").fill(egui::Color32::from_rgb(195, 65, 65));
            if ui.add(stop_btn).clicked() {
                *is_playing = false;
                // Restore ECS from levelStorage when exiting Play mode.
                levelApplier::apply_level_to_ecs();
            }
            ui.colored_label(
                egui::Color32::from_rgb(90, 225, 130),
                "SIMULATING (PLAY MODE)",
            );
        } else {
            let play_btn = egui::Button::new("▶ Play").fill(egui::Color32::from_rgb(55, 155, 85));
            if ui.add(play_btn).clicked() {
                // Push current levelStorage into ECS and spawn the dedicated Play camera.
                levelApplier::apply_level_to_ecs();
                *play_camera = Camera::default();
                *is_playing = true;
            }
            ui.colored_label(egui::Color32::from_gray(170), "EDIT MODE");
        }

        let active_camera = if *is_playing {
            play_camera
        } else {
            editor_camera
        };

        ui.separator();
        if ui.button("Reset Camera").clicked() {
            *active_camera = Camera::default();
        }

        ui.separator();
        ui.add(
            egui::Slider::new(&mut active_camera.fov_deg, 30.0..=110.0)
                .text("FOV")
                .suffix("°"),
        );

        ui.separator();
        ui.label(format!("{}x{} | {} tris (ECS)", width, height, tri_count));
    });
}
