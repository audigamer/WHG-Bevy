use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use crate::common::components::{Player, Wall};
use crate::common::layers::Layers;
use crate::systems::collision::Collider;

pub struct WallPlugin;

impl Plugin for WallPlugin {
    fn build(&self, app: &mut App) {
        //app.add_systems(Startup, spawn_wall_system);
        //     .add_systems(Update, );
    }
}

const OUTLINE_SIZE: f32 = 6.0;

fn spawn_wall_system(commands: Commands) {
    spawn_walls_at(vec![
        (Vec2::new(0.0, -96.0), Vec2::new(144.0, 48.0))
    ], commands)
}


fn spawn_wall_at(position: Vec2, size: Vec2, commands: &mut Commands) {
    let shape = shapes::Rectangle {
        extents: size,
        ..default()
    };

    commands.spawn((
        Wall { size },
        ShapeBuilder::with(&shape)
            .fill(Color::srgb_u8(171, 165, 255))
            .stroke((Color::BLACK, 6.0))
            .build(),
        Collider::rectangle(size.x + OUTLINE_SIZE, size.y + OUTLINE_SIZE),
        Transform::from_xyz(position.x, position.y, Layers::WALL)
    ));
}


pub fn spawn_walls_at(positions_sizes: Vec<(Vec2, Vec2)>, mut commands: Commands) {
    for (position, size) in positions_sizes {
        spawn_wall_at(position, size, &mut commands)
    }
}