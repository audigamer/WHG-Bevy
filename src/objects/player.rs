use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use crate::systems::collision::{calculate_slide_movement, Collider};
use crate::common::components::{PlayerEnemyCollider, Player, Wall, PlayerWallCollider, Checkpoint, CheckpointType};
use crate::common::events::PlayerDiedEvent;
use crate::common::layers::Layers;

pub struct PlayerPlugin;

const FILL_SIZE: f32 = 24.0;
const OUTLINE_SIZE: f32 = 7.0;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player)
            .add_systems(Update, player_move_system)
            .add_observer(died);
    }
}


fn spawn_player(mut commands: Commands, spawn_cp_query: Query<(&Checkpoint, &Transform)>) {
    let shape = shapes::Rectangle {
        extents: Vec2::new(FILL_SIZE + OUTLINE_SIZE, FILL_SIZE + OUTLINE_SIZE),
        ..default()
    };

    let spawn_cp_transform = spawn_cp_query
        .iter()
        .find_map(|(cp, transform)| {
            (cp.checkpoint_type == CheckpointType::Start).then_some(transform)
        })
        .expect("Start checkpoint is missing from level");

    commands.spawn((
        Player,
        ShapeBuilder::with(&shape)
            .fill(Color::srgb(1.0, 0.0, 0.0))
            .stroke((Color::BLACK, OUTLINE_SIZE))
            .build(),
        PlayerEnemyCollider(Collider::rectangle(FILL_SIZE, FILL_SIZE)),
        PlayerWallCollider(Collider::rectangle(FILL_SIZE + 2.0 * OUTLINE_SIZE, FILL_SIZE + 2.0 * OUTLINE_SIZE)),
        Transform::from_xyz(
            spawn_cp_transform.translation.x,
            spawn_cp_transform.translation.y,
            Layers::PLAYER),
    ));
}

fn player_move_system(
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut player_query: Query<(&mut Transform, &PlayerWallCollider), With<Player>>,
    wall_query: Query<(&Transform, &Collider), (With<Wall>, Without<Player>)>
) {
    let horizontal_input = get_axis(&input, KeyCode::KeyA, KeyCode::KeyD);
    let vertical_input = get_axis(&input, KeyCode::KeyS, KeyCode::KeyW);

    let delta_scaling = 240.0 * time.delta_secs();
    let intended_movement = Vec2::new(horizontal_input, vertical_input) * delta_scaling;

    if intended_movement == Vec2::ZERO { return; }

    let Ok((mut transform, player_wall_collider)) = player_query.single_mut() else { return; };

    // Abstracted call handles all the sliding logic
    let allowed_movement = calculate_slide_movement(
        transform.translation.truncate(),
        intended_movement,
        &player_wall_collider.0,
        &wall_query
    );

    move_player(&mut transform, allowed_movement);
}

fn move_player(transform: &mut Transform, distance: Vec2) {
    transform.translation.x += distance.x;
    transform.translation.y += distance.y;
}

fn get_axis(input: &Res<ButtonInput<KeyCode>>, negative: KeyCode, positive: KeyCode) -> f32 {
    let neg = if input.pressed(negative) { 1.0 } else { 0.0 };
    let pos = if input.pressed(positive) { 1.0 } else { 0.0 };
    pos - neg
}

fn died(_trigger: On<PlayerDiedEvent>, mut query: Query<&mut Transform, With<Player>>) {
    //let death_kind = trigger.event().kind;
    //println!("Player died! Reason: {:?}", death_kind);

    if let Ok(mut transform) = query.single_mut() {
        transform.translation = Vec3::new(0.0, 0.0, Layers::PLAYER);
    }
}