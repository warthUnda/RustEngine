//! `eframe` + `egui` editor application hosting the OpenGL (`glow`) 3D viewport.

use std::sync::{Arc, Mutex};

use eframe::{egui, egui_glow};

use crate::{
    coreSystems::systems::renderer::{Camera, GlRenderer, RenderInstance, renderConfigs},
    editor::{
        editorMain,
        gui::{
            crossBuild::{CrossBuildState, draw_cross_build_controls},
            partCreatorGui::{PartCreatorState, draw_part_creator_panel},
            playControlsGui::draw_play_controls_bar,
            viewportCursorGui::{CursorInfo, handle_viewport_cursor},
        },
    },
};

/// Holds separate cameras for Edit mode (`editor`) and Play mode (`play`)
/// so Play movement & collisions never disturb the editor camera.
#[derive(Debug, Clone, Copy, Default)]
pub struct CameraRig {
    pub editor: Camera,
    pub play: Camera,
}

impl CameraRig {
    pub fn active(&self, is_playing: bool) -> &Camera {
        if is_playing {
            &self.play
        } else {
            &self.editor
        }
    }

    pub fn active_mut(&mut self, is_playing: bool) -> &mut Camera {
        if is_playing {
            &mut self.play
        } else {
            &mut self.editor
        }
    }
}

pub struct RuntimeGuiApp {
    /// Shared OpenGL renderer passed into `egui_glow::CallbackFn` each frame.
    gl_renderer: Arc<Mutex<GlRenderer>>,
    /// Per-frame GPU draw list populated from `ecsStorage`.
    instances: Vec<RenderInstance>,
    cameras: CameraRig,
    is_playing: bool,
    last_tri_count: usize,
    viewport_size: [u16; 2],
    part_creator: PartCreatorState,
    cursor: CursorInfo,
    cross_build: CrossBuildState,
}

impl RuntimeGuiApp {
    /// Initializes the `GlRenderer` using the OpenGL context created by `eframe`.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let gl = cc
            .gl
            .as_ref()
            .expect("eframe must be configured with the `glow` OpenGL backend");
        let renderer = GlRenderer::new(gl).expect("Failed to initialize OpenGL renderer");

        Self {
            gl_renderer: Arc::new(Mutex::new(renderer)),
            instances: Vec::new(),
            cameras: CameraRig::default(),
            is_playing: false,
            last_tri_count: 0,
            viewport_size: [renderConfigs::width, renderConfigs::height],
            part_creator: PartCreatorState::default(),
            cursor: CursorInfo::default(),
            cross_build: CrossBuildState::default(),
        }
    }
}

impl eframe::App for RuntimeGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let dt = ui.ctx().input(|i| i.stable_dt).clamp(0.001, 0.05);

        egui::Panel::top("editor_controls").show(ui, |ui| {
            draw_play_controls_bar(
                ui,
                &mut self.is_playing,
                &mut self.cameras.editor,
                &mut self.cameras.play,
                self.viewport_size[0],
                self.viewport_size[1],
                self.last_tri_count,
            );
            ui.horizontal_wrapped(|ui| {
                draw_cross_build_controls(ui, &mut self.cross_build, self.is_playing);
            });
        });

        egui::Panel::left("part_creator_panel")
            .default_size(250.0)
            .show(ui, |ui| {
                draw_part_creator_panel(ui, &mut self.part_creator, self.is_playing);
            });

        egui::Panel::bottom("editor_status").show(ui, |ui| {
            let active_cam = self.cameras.active(self.is_playing);
            let cam_label = if self.is_playing {
                "Play Camera"
            } else {
                "Editor Camera"
            };
            ui.horizontal_wrapped(|ui| {
                ui.label(format!(
                    "{}: ({:.2}, {:.2}, {:.2}) yaw: {:.2}",
                    cam_label,
                    active_cam.position.x,
                    active_cam.position.y,
                    active_cam.position.z,
                    active_cam.yaw
                ));
                ui.separator();
                if self.cursor.hovered {
                    ui.label(format!("Cursor: ({}, {})", self.cursor.fb_x, self.cursor.fb_y));
                } else {
                    ui.label("Cursor: --");
                }
                ui.separator();
                ui.label("LMB: select/drag part | RMB: turn | Scroll: zoom | WASD/Space/Shift/QE");
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            let accept_input =
                ui.ctx().input(|i| i.focused) && !ui.ctx().egui_wants_keyboard_input();

            // 1. Step active camera (editor fly-cam in Edit mode, physics play-cam in Play mode).
            self.last_tri_count = editorMain::step_editor_frame(
                &mut self.instances,
                self.cameras.active_mut(self.is_playing),
                accept_input,
                self.is_playing,
                dt,
            );

            // 2. Reserve the full central panel area for the OpenGL 3D viewport.
            let avail = ui.available_size();
            let display_size = egui::vec2(avail.x.max(1.0), avail.y.max(1.0));
            let (rect, response) = ui.allocate_exact_size(display_size, egui::Sense::click_and_drag());

            let vp_w = rect.width().round().clamp(1.0, f32::from(u16::MAX)) as u16;
            let vp_h = rect.height().round().clamp(1.0, f32::from(u16::MAX)) as u16;
            self.viewport_size = [vp_w, vp_h];

            // 3. Schedule a custom OpenGL paint callback inside `rect`.
            //    `egui_glow` executes this closure on the GL thread during frame presentation.
            let gl_renderer = Arc::clone(&self.gl_renderer);
            let camera = *self.cameras.active(self.is_playing);
            let instances = self.instances.clone();
            let callback = egui::PaintCallback {
                rect,
                callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                    let vp = info.viewport_in_pixels();
                    let viewport_px = [vp.left_px, vp.from_bottom_px, vp.width_px, vp.height_px];
                    gl_renderer.lock().unwrap().paint(
                        painter.gl(),
                        viewport_px,
                        &camera,
                        &instances,
                        editorMain::EDITOR_CLEAR_COLOR,
                    );
                })),
            };
            ui.painter().add(callback);

            // 4. Draw 2D editor overlays (crosshair + selection ring) on top of the 3D viewport.
            self.cursor = handle_viewport_cursor(
                ui,
                rect,
                &response,
                vp_w,
                vp_h,
                self.cameras.active_mut(self.is_playing),
                &mut self.part_creator.selected_part,
                self.is_playing,
            );
        });

        ui.ctx().request_repaint();
    }

    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        if let Some(gl) = gl {
            self.gl_renderer.lock().unwrap().destroy(gl);
        }
    }
}

pub fn run() -> eframe::Result {
    let win_w = (f32::from(renderConfigs::width) + 280.0).max(1080.0);
    let win_h = (f32::from(renderConfigs::height) + 180.0).max(580.0);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RustProject Editor (OpenGL / glow)")
            .with_inner_size([win_w, win_h]),
        // Request a 24-bit depth buffer so OpenGL `DEPTH_TEST` sorts 3D triangles correctly.
        depth_buffer: 24,
        ..Default::default()
    };

    eframe::run_native(
        "RustProject Editor",
        options,
        Box::new(|cc| Ok(Box::new(RuntimeGuiApp::new(cc)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_configs_are_accessible_from_owning_modules() {
        use crate::coreSystems::systems::{
            ecs::ecsConfigs::MAX_ENTITIES,
            renderer::renderConfigs::{height, width},
        };
        const {
            assert!(width > 0 && height > 0);
            assert!(MAX_ENTITIES > 0);
        }
    }

    #[test]
    fn play_camera_is_separate_from_editor_camera() {
        use crate::coreSystems::model::Geometry::vec3;

        let mut cameras = CameraRig::default();
        cameras.editor.position = vec3::new(10.0, 5.0, 12.0);
        cameras.editor.yaw = 0.75;

        // Entering Play resets the dedicated play camera without touching editor_camera.
        cameras.play = Camera::default();
        assert_eq!(cameras.active(true).position, Camera::default().position);
        assert_eq!(cameras.active(false).position, vec3::new(10.0, 5.0, 12.0));

        // Moving the active camera in Play mode only moves `play`, leaving `editor` intact.
        cameras.active_mut(true).position = vec3::new(1.0, 0.0, -4.0);
        assert_eq!(cameras.play.position, vec3::new(1.0, 0.0, -4.0));
        assert_eq!(cameras.editor.position, vec3::new(10.0, 5.0, 12.0));
        assert_eq!(cameras.editor.yaw, 0.75);
    }
}
