use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use crate::common::layers::Layers;

pub struct FloorPlugin;
// Will be responsible for floor and void stuff later
// For now only draws 48x48 square tiling
impl Plugin for FloorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, draw_floor);
    }
}

fn draw_floor(mut commands: Commands) {
    let tile_size = 48.0;
    let grid_size_x = 38;
    let grid_size_y = 22;

    let shape = shapes::Rectangle {
        extents: Vec2::splat(tile_size),
        origin: shapes::RectangleOrigin::Center,
        ..default()
    };

    for x in 0..grid_size_x {
        for y in 0..grid_size_y {
            let is_even = (x + y) % 2 == 0;
            let tile_color = if is_even {
                Color::srgb_u8(245, 245, 255)
            } else {
                Color::srgb_u8(212, 212, 255)
            };

            commands.spawn((
                ShapeBuilder::with(&shape)
                    .fill(tile_color)
                    .build(),
                Transform::from_xyz(
                    x as f32 * tile_size - tile_size / 2.0 + 48.0,
                    y as f32 * tile_size - grid_size_y as f32 * tile_size + tile_size / 2.0,
                    Layers::FLOOR,
                ),
            ));
        }
    }
}