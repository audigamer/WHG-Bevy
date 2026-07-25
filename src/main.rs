use std::num::NonZeroU32;
use bevy::prelude::*;
use bevy::window::PresentMode;
use bevy_prototype_lyon::prelude::*;

mod common;
pub mod objects;
pub mod systems;
pub mod plugins;

use objects::player::PlayerPlugin;
use objects::enemy::EnemyPlugin;
use objects::floor::FloorPlugin;
use crate::objects::camera::CameraPlugin;
use plugins::loader::LoaderPlugin;
use crate::objects::checkpoint::CheckpointPlugin;
use crate::objects::movement::MovementPlugin;
use crate::plugins::cheats::CheatPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "World's Bevyest Game".into(),
                desired_maximum_frame_latency: NonZeroU32::new(1),
                present_mode: PresentMode::Mailbox,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(ShapePlugin)
        .add_plugins(PlayerPlugin)
        .add_plugins(EnemyPlugin)
        .add_plugins(FloorPlugin)
        .add_plugins(CheckpointPlugin)
        .add_plugins(CameraPlugin)
        .add_plugins(LoaderPlugin)
        .add_plugins(MovementPlugin)
        .add_plugins(CheatPlugin)
        .run();
}