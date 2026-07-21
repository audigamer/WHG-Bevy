use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use crate::systems::collision::{check_overlap, Collider};
use crate::common::components::{Enemy, MovementMode, Player, PlayerEnemyCollider};
use crate::common::enums::PlayerDeathKind;
use crate::common::events::PlayerDiedEvent;

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, enemy_player_collision);
    }
}


const RADIUS: f32 = 8.0;
const OUTLINE_SIZE: f32 = 6.0;


fn shape(radius: f32) -> shapes::Circle {
    shapes::Circle {
        radius,
        ..default()
    }
}

// Old hard coded function
// fn spawn_enemy_system(commands: Commands) {
//     let transforms = vec![
//         Transform::from_xyz(48.0, 48.0, Layers::ENEMY),
//         Transform::from_xyz(96.0, 96.0, Layers::ENEMY),
//         Transform::from_xyz(144.0, 96.0, Layers::ENEMY)
//     ];
//     spawn_enemies_at(transforms, commands);
// }


fn spawn_enemy_at(transform: Transform, mut commands: Commands) {
    let shape = shape(RADIUS + OUTLINE_SIZE / 2.0);

    commands.spawn((
        Enemy,
        ShapeBuilder::with(&shape)
            .fill(Color::srgb(0.0, 0.0, 1.0))
            .stroke((Color::BLACK, OUTLINE_SIZE))
            .build(),
        Collider::circle(RADIUS),
        transform
    ));
}


pub fn spawn_enemies_at(transforms: Vec<Transform>, mut commands: Commands) {
    let shape = shape(RADIUS + OUTLINE_SIZE / 2.0);
    let built_shape = ShapeBuilder::with(&shape)
        .fill(Color::srgb(0.0, 0.0, 1.0))
        .stroke((Color::BLACK, OUTLINE_SIZE))
        .build();
    let collider = Collider::circle(RADIUS + OUTLINE_SIZE / 2.0);

    for transform in transforms {
        commands.spawn((
            Enemy,
            built_shape.clone(),
            collider.clone(),
            MovementMode::Velocity {
                start: transform,
                linear_velocity: Vec2::new(0.0, 0.0),
                angular_velocity: 0.0
            }
        ));
    }
}


fn enemy_player_collision(
    player_query: Query<(&Transform, &PlayerEnemyCollider), With<Player>>,
    enemy_query: Query<(&Transform, &Collider), With<Enemy>>,
    mut commands: Commands
) {
    let Ok((player_transform, player_enemy_collider)) = player_query.single() else {
        return;
    };

    for (enemy_transform, enemy_collider) in enemy_query.iter() {
        if check_overlap(
            player_transform.translation.truncate(),
            &player_enemy_collider.0,
            enemy_transform.translation.truncate(),
            enemy_collider
        ) {
            commands.trigger(PlayerDiedEvent { kind: PlayerDeathKind::ENEMY })
        }
    }
}