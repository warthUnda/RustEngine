use eframe::egui;

use crate::{
    coreSystems::{
        model::Geometry::vec3,
        systems::renderer::{
            math::ProjectionMath::{focal_length, project_point, to_view_space},
            Camera,
        },
    },
    editor::levelData::{levelApplier, levelStorage},
};

#[derive(Debug, Clone, Copy, Default)]
pub struct CursorInfo {
    pub hovered: bool,
    pub fb_x: i32,
    pub fb_y: i32,
}

/// Handles cursor interaction inside the 3D viewport:
/// - Tracks framebuffer cursor position & draws a crosshair
/// - Left-click picks the closest part in `levelStorage`
/// - Left-drag (in Edit mode) moves the selected part and syncs to ECS
/// - Right-drag rotates the camera yaw
/// - Scroll wheel zooms camera forward/backward
#[allow(clippy::too_many_arguments)]
pub fn handle_viewport_cursor(
    ui: &mut egui::Ui,
    viewport_rect: egui::Rect,
    response: &egui::Response,
    fb_width: u16,
    fb_height: u16,
    camera: &mut Camera,
    selected_part: &mut Option<usize>,
    is_playing: bool,
) -> CursorInfo {
    let mut info = CursorInfo::default();
    let painter = ui.painter_at(viewport_rect);
    let focal = focal_length(fb_height, camera.fov_deg);

    let scale_x = viewport_rect.width() / f32::from(fb_width).max(1.0);
    let scale_y = viewport_rect.height() / f32::from(fb_height).max(1.0);

    // Highlight the currently selected part's projected center
    if let Some(sel_idx) = *selected_part {
        if let Some(part) = levelStorage::get_part(sel_idx) {
            let world = vec3::new(part.position.x, part.position.y, part.position.z);
            let view = to_view_space(world, camera);
            if view.z < -camera.near {
                let sv = project_point(view, fb_width, fb_height, focal);
                let screen_pos = egui::pos2(
                    viewport_rect.left() + sv.x * scale_x,
                    viewport_rect.top() + sv.y * scale_y,
                );
                if viewport_rect.contains(screen_pos) {
                    painter.circle_stroke(
                        screen_pos,
                        10.0,
                        egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 220, 80)),
                    );
                }
            }
        }
    }

    // Track pointer & draw crosshair cursor
    if let Some(pointer_pos) = response.hover_pos() {
        if viewport_rect.contains(pointer_pos) {
            info.hovered = true;
            let norm_x = (pointer_pos.x - viewport_rect.left()) / viewport_rect.width().max(1.0);
            let norm_y = (pointer_pos.y - viewport_rect.top()) / viewport_rect.height().max(1.0);
            info.fb_x = (norm_x * f32::from(fb_width)) as i32;
            info.fb_y = (norm_y * f32::from(fb_height)) as i32;

            let stroke = egui::Stroke::new(1.5, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 190));
            painter.line_segment(
                [pointer_pos - egui::vec2(8.0, 0.0), pointer_pos + egui::vec2(8.0, 0.0)],
                stroke,
            );
            painter.line_segment(
                [pointer_pos - egui::vec2(0.0, 8.0), pointer_pos + egui::vec2(0.0, 8.0)],
                stroke,
            );

            // Scroll wheel moves camera forward/back in Edit mode only (don't bypass Play physics)
            if !is_playing {
                let scroll_y = ui.ctx().input(|i| i.smooth_scroll_delta.y);
                if scroll_y.abs() > 0.1 {
                    let forward = [-camera.yaw.sin(), -camera.yaw.cos()];
                    let step = scroll_y * 0.005;
                    camera.position.x += forward[0] * step;
                    camera.position.z += forward[1] * step;
                }
            }
        }
    }

    // Left-click selects the closest projected part under the cursor
    if response.clicked_by(egui::PointerButton::Primary) {
        if let Some(click_pos) = response.interact_pointer_pos() {
            let parts = levelStorage::get_parts();
            let mut best: Option<(usize, f32)> = None;

            for (idx, part) in parts.iter().enumerate() {
                let world = vec3::new(part.position.x, part.position.y, part.position.z);
                let view = to_view_space(world, camera);
                if view.z >= -camera.near {
                    continue;
                }
                let sv = project_point(view, fb_width, fb_height, focal);
                let screen_pos = egui::pos2(
                    viewport_rect.left() + sv.x * scale_x,
                    viewport_rect.top() + sv.y * scale_y,
                );
                let dist = screen_pos.distance(click_pos);
                if dist <= 60.0 && best.is_none_or(|(_, best_d)| dist < best_d) {
                    best = Some((idx, dist));
                }
            }

            *selected_part = best.map(|(idx, _)| idx);
        }
    }

    // Left-drag moves the selected part in Edit mode
    if !is_playing && response.dragged_by(egui::PointerButton::Primary) {
        if let Some(sel_idx) = *selected_part {
            let delta = response.drag_delta();
            if delta.length_sq() > 0.0 {
                if let Some(mut part) = levelStorage::get_part(sel_idx) {
                    let right = [camera.yaw.cos(), -camera.yaw.sin()];
                    let move_scale = 0.01;
                    part.position.x += right[0] * delta.x * move_scale;
                    part.position.z += right[1] * delta.x * move_scale;
                    part.position.y -= delta.y * move_scale;
                    levelStorage::update_part(sel_idx, part);
                    levelApplier::apply_level_to_ecs();
                }
            }
        }
    }

    // Right-drag rotates the camera yaw
    if response.dragged_by(egui::PointerButton::Secondary) {
        let delta = response.drag_delta();
        camera.yaw -= delta.x * 0.008;
    }

    info
}
