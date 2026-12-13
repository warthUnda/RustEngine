#[allow(non_snake_case)]
mod Gui;
#[allow(dead_code, non_snake_case)]
mod coreSystems;
#[allow(dead_code, non_snake_case)]
mod editor;
#[allow(dead_code, non_snake_case)]
mod runTime;
#[allow(dead_code, non_snake_case)]
mod windowsLibrary;

fn main() {
    editor::levelData::levelStorage::init_default_level();
    editor::levelData::levelApplier::apply_level_to_ecs();
    Gui::run().expect("Failed to start editor GUI");
}
