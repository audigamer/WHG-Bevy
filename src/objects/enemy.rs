use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use crate::systems::collision::{check_overlap, Collider};
use crate::common::components::{Enemy, Player, PlayerEnemyCollider};
use crate::common::enums::PlayerDeathKind;
use crate::common::events::PlayerDiedEvent;

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, enemy_player_collision);
    }
}


const RADIUS: f32 = 7.0;
const OUTLINE_SIZE: f32 = 7.0;

const LENIENT_EPSILON: f32 = 0.1;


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


// fn spawn_enemy_at(transform: Transform, mut commands: Commands) {
//     let shape = shape(RADIUS + OUTLINE_SIZE / 2.0);
//
//     commands.spawn((
//         Enemy,
//         ShapeBuilder::with(&shape)
//             .fill(Color::srgb(0.0, 0.0, 1.0))
//             .stroke((Color::BLACK, OUTLINE_SIZE))
//             .build(),
//         Collider::circle(RADIUS),
//         transform
//     ));
// }


pub fn spawn_enemies_at(transforms: Vec<Transform>, parents: Vec<Option<&(Transform, Entity)>>, mut commands: Commands) {
    let shape = shape(RADIUS + OUTLINE_SIZE / 2.0);
    let built_shape = ShapeBuilder::with(&shape)
        .fill(Color::srgb(0.0, 0.0, 1.0))
        .stroke((Color::BLACK, OUTLINE_SIZE))
        .build();
    let collider = Collider::circle(RADIUS + OUTLINE_SIZE - LENIENT_EPSILON);

    for (transform, parent) in transforms.into_iter().zip(parents) {

        let mut adjusted_transform = transform.clone();

        if let Some((parent_transform, _)) = parent {
            adjusted_transform = transform_relative_to(&transform, &parent_transform);
        }

        let mut entity_cmds = commands.spawn((
            Enemy,
            built_shape.clone(),
            collider.clone(),
            adjusted_transform,
            Visibility::default(),
        ));

        if let Some((_, parent_entity)) = parent {
            entity_cmds.insert(ChildOf(*parent_entity));
        }
    }
}


fn transform_relative_to(target: &Transform, reference: &Transform) -> Transform {
    let target_affine = target.compute_affine();
    let reference_affine = reference.compute_affine();

    let relative_affine = reference_affine.inverse() * target_affine;

    let (scale, rotation, translation) = relative_affine.to_scale_rotation_translation();

    Transform {
        translation,
        rotation,
        scale,
    }
}


fn enemy_player_collision(
    player_query: Query<(&GlobalTransform, &PlayerEnemyCollider), With<Player>>,
    enemy_query: Query<(&GlobalTransform, &Collider), With<Enemy>>,
    mut commands: Commands
) {
    let Ok((player_transform, player_enemy_collider)) = player_query.single() else {
        return;
    };

    for (enemy_transform, enemy_collider) in enemy_query.iter() {
        if check_overlap(
            player_transform,
            &player_enemy_collider.0,
            enemy_transform,
            enemy_collider
        ) {
            commands.trigger(PlayerDiedEvent { kind: PlayerDeathKind::ENEMY })
        }
    }
}