use bevy::prelude::*;
use crate::common::components::Player;

pub struct CheatPlugin;

impl Plugin for CheatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, teleport_player_to_cursor);
    }
}

fn teleport_player_to_cursor(
    keyboard: Res<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut player_transform: Single<&mut Transform, With<Player>>,
) {
    if !keyboard.just_pressed(KeyCode::KeyT) {
        return;
    }

    let Some(cursor_position) = window.cursor_position() else {
        return;
    };

    let (camera, camera_transform) = *camera;

    if let Ok(world_position) = camera.viewport_to_world_2d(camera_transform, cursor_position) {
        player_transform.translation.x = world_position.x;
        player_transform.translation.y = world_position.y;
    }
}