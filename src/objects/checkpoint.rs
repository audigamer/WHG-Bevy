use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use crate::common::components::{Checkpoint, CheckpointType, Enemy, Player, PlayerEnemyCollider, PlayerWallCollider};
use crate::common::events::CheckpointSaveEvent;
use crate::common::layers::Layers;
use crate::systems::collision::{check_overlap, Collider};

#[derive(Resource, Default)]
pub struct ActiveSpawnPoint(pub Vec2);
pub struct CheckpointPlugin;


impl Plugin for CheckpointPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveSpawnPoint>()
            .add_systems(Update, player_checkpoint_collision);
    }
}

pub fn spawn_checkpoints_at(
    mut commands: Commands,
    data: Vec<(Vec2, Vec2, CheckpointType)>,
    mut spawn_point: ResMut<ActiveSpawnPoint>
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

        if checkpoint_type == CheckpointType::Start {
            spawn_point.0 = Vec2::new(pos.x, pos.y);
            println!("Set Active Spawn Point");
            println!("{}", spawn_point.0)
        }
    }
}


fn player_checkpoint_collision(
    player_query: Query<(&GlobalTransform, &PlayerWallCollider), With<Player>>,
    checkpoint_query: Query<(&GlobalTransform, &Collider), With<Checkpoint>>,
    mut active_spawn_point: ResMut<ActiveSpawnPoint>,
    mut commands: Commands
) {
    let Ok((player_transform, player_wall_collider)) = player_query.single() else {
        return;
    };

    for (cp_transform, cp_collider) in checkpoint_query.iter() {
        if check_overlap(
            player_transform,
            &player_wall_collider.0,
            cp_transform,
            cp_collider
        ) {
            active_spawn_point.0 = Vec2::new(cp_transform.translation().x, cp_transform.translation().y);
            commands.trigger(CheckpointSaveEvent)
        }
    }
}