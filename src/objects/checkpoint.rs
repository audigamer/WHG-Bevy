use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use crate::common::components::{Checkpoint, CheckpointType};
use crate::common::layers::Layers;
use crate::systems::collision::Collider;

pub struct CheckpointPlugin;

impl Plugin for CheckpointPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, checkpoints);
    }
}

fn checkpoints() {

}

pub fn spawn_checkpoints_at(
    mut commands: Commands,
    data: Vec<(Vec2, Vec2, CheckpointType)>
) {
    for (pos, size, checkpoint_type) in data {
        let shape = shapes::Rectangle {
            extents: size,
            ..default()
        };

        commands.spawn((
            Checkpoint { size, checkpoint_type },
            Transform::from_xyz(pos.x, pos.y, Layers::CHECKPOINT),
            Collider::rectangle(size.x, size.y),
            ShapeBuilder::with(&shape)
                .fill(Color::srgb_u8(168, 252, 164))
                .build(),
        ));
    }
}