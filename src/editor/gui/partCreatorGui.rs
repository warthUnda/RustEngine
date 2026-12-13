use eframe::egui;

use crate::{
    coreSystems::{
        model::verticeInfo::{
            SHAPE_CUBE, SHAPE_PLANE, SHAPE_SPHERE, SHAPE_TRIANGLE, SHAPE_TRIANGLE_2,
        },
        systems::ecs::ecsDataLayout::ecsLayout::{Direction, Position, Rotation, Visual},
    },
    editor::levelData::{
        levelApplier,
        levelStorage::{self, LevelPart},
    },
};

pub const SHAPE_OPTIONS: &[(u32, &str)] = &[
    (SHAPE_CUBE, "0: Cube"),
    (SHAPE_PLANE, "1: Plane"),
    (SHAPE_TRIANGLE, "2: Triangle"),
    (SHAPE_SPHERE, "3: Sphere"),
    (SHAPE_TRIANGLE_2, "4: Triangle (Alt)"),
];

pub fn shape_label(shape_id: u32) -> &'static str {
    SHAPE_OPTIONS
        .iter()
        .find(|&&(id, _)| id == shape_id)
        .map_or("Unknown", |&(_, label)| label)
}

pub struct PartCreatorState {
    pub draft: LevelPart,
    pub selected_part: Option<usize>,
    next_index: usize,
}

impl Default for PartCreatorState {
    fn default() -> Self {
        Self {
            draft: LevelPart {
                name: "Part 1".to_string(),
                ..Default::default()
            },
            selected_part: None,
            next_index: 1,
        }
    }
}

pub fn draw_part_creator_panel(
    ui: &mut egui::Ui,
    state: &mut PartCreatorState,
    is_playing: bool,
) {
    ui.heading("Part Creator");
    if is_playing {
        ui.colored_label(
            egui::Color32::from_rgb(245, 184, 72),
            "Stop Play mode to edit level parts.",
        );
    }
    ui.separator();

    ui.add_enabled_ui(!is_playing, |ui| {
        ui.horizontal(|ui| {
            ui.label("Name:");
            ui.text_edit_singleline(&mut state.draft.name);
        });

        egui::ComboBox::from_label("Shape")
            .selected_text(shape_label(state.draft.shape_id))
            .show_ui(ui, |ui| {
                for &(id, label) in SHAPE_OPTIONS {
                    ui.selectable_value(&mut state.draft.shape_id, id, label);
                }
            });

        ui.label("Position:");
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut state.draft.position.x)
                    .speed(0.1)
                    .prefix("X: "),
            );
            ui.add(
                egui::DragValue::new(&mut state.draft.position.y)
                    .speed(0.1)
                    .prefix("Y: "),
            );
            ui.add(
                egui::DragValue::new(&mut state.draft.position.z)
                    .speed(0.1)
                    .prefix("Z: "),
            );
        });

        ui.label("Rotation:");
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut state.draft.orientation.pitch)
                    .speed(0.05)
                    .prefix("P: "),
            );
            ui.add(
                egui::DragValue::new(&mut state.draft.orientation.yaw)
                    .speed(0.05)
                    .prefix("Y: "),
            );
            ui.add(
                egui::DragValue::new(&mut state.draft.orientation.roll)
                    .speed(0.05)
                    .prefix("R: "),
            );
        });

        ui.label("Direction (Play velocity):");
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut state.draft.direction.x)
                    .speed(0.1)
                    .prefix("X: "),
            );
            ui.add(
                egui::DragValue::new(&mut state.draft.direction.y)
                    .speed(0.1)
                    .prefix("Y: "),
            );
            ui.add(
                egui::DragValue::new(&mut state.draft.direction.z)
                    .speed(0.1)
                    .prefix("Z: "),
            );
        });

        ui.horizontal(|ui| {
            ui.label("Color:");
            let mut rgb = [
                state.draft.visual.r,
                state.draft.visual.g,
                state.draft.visual.b,
            ];
            if ui.color_edit_button_srgb(&mut rgb).changed() {
                state.draft.visual = Visual {
                    r: rgb[0],
                    g: rgb[1],
                    b: rgb[2],
                };
            }
        });

        if ui.button("+ Create Part").clicked() {
            let new_idx = levelStorage::add_part(state.draft.clone());
            levelApplier::apply_level_to_ecs();
            state.selected_part = Some(new_idx);
            state.next_index += 1;
            state.draft.name = format!("Part {}", state.next_index);
            state.draft.position = Position {
                x: 0.0,
                y: 0.0,
                z: -3.2,
            };
            state.draft.orientation = Rotation::default();
            state.draft.direction = Direction::default();
        }
    });

    ui.separator();
    ui.heading("Level Storage");

    let parts = levelStorage::get_parts();
    let mut delete_idx: Option<usize> = None;

    egui::ScrollArea::vertical()
        .max_height(160.0)
        .show(ui, |ui| {
            for (idx, part) in parts.iter().enumerate() {
                let selected = state.selected_part == Some(idx);
                ui.horizontal(|ui| {
                    let label = format!("[{}] {} ({})", idx, part.name, shape_label(part.shape_id));
                    if ui.selectable_label(selected, label).clicked() {
                        state.selected_part = Some(idx);
                    }
                    if !is_playing && ui.small_button("X").clicked() {
                        delete_idx = Some(idx);
                    }
                });
            }
        });

    if let Some(idx) = delete_idx {
        levelStorage::remove_part(idx);
        levelApplier::apply_level_to_ecs();
        if state.selected_part == Some(idx) {
            state.selected_part = None;
        } else if let Some(sel) = state.selected_part {
            if sel > idx {
                state.selected_part = Some(sel - 1);
            }
        }
    }

    if let Some(sel_idx) = state.selected_part {
        if let Some(mut part) = levelStorage::get_part(sel_idx) {
            ui.separator();
            ui.heading(format!("Selected [{}]", sel_idx));

            let mut changed = false;
            ui.add_enabled_ui(!is_playing, |ui| {
                egui::ComboBox::from_id_salt("selected_shape_combo")
                    .selected_text(shape_label(part.shape_id))
                    .show_ui(ui, |ui| {
                        for &(id, label) in SHAPE_OPTIONS {
                            if ui.selectable_value(&mut part.shape_id, id, label).changed() {
                                changed = true;
                            }
                        }
                    });

                ui.horizontal(|ui| {
                    changed |= ui
                        .add(egui::DragValue::new(&mut part.position.x).speed(0.05).prefix("X: "))
                        .changed();
                    changed |= ui
                        .add(egui::DragValue::new(&mut part.position.y).speed(0.05).prefix("Y: "))
                        .changed();
                    changed |= ui
                        .add(egui::DragValue::new(&mut part.position.z).speed(0.05).prefix("Z: "))
                        .changed();
                });

                ui.horizontal(|ui| {
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut part.orientation.pitch)
                                .speed(0.05)
                                .prefix("P: "),
                        )
                        .changed();
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut part.orientation.yaw)
                                .speed(0.05)
                                .prefix("Y: "),
                        )
                        .changed();
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut part.orientation.roll)
                                .speed(0.05)
                                .prefix("R: "),
                        )
                        .changed();
                });

                ui.horizontal(|ui| {
                    ui.label("RGB:");
                    let mut rgb = [part.visual.r, part.visual.g, part.visual.b];
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        part.visual = Visual {
                            r: rgb[0],
                            g: rgb[1],
                            b: rgb[2],
                        };
                        changed = true;
                    }
                });
            });

            if changed {
                levelStorage::update_part(sel_idx, part);
                levelApplier::apply_level_to_ecs();
            }
        }
    }
}
