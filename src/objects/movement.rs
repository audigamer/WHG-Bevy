use bevy::prelude::*;
use crate::common::components::MovementMode;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (setup_new_movements, movement_system).chain());
    }
}

fn setup_new_movements(
    mut commands: Commands,
    query: Query<(Entity, &MovementMode), Added<MovementMode>>,
) {
    for (entity, mode) in &query {
        match mode {
            MovementMode::Static(transform) => {
                commands.entity(entity).insert(*transform);
            }
            MovementMode::Velocity { start, .. } => {
                commands.entity(entity).insert(*start);
            }
            MovementMode::Timeline(timeline) => {
                let transform = timeline.evaluate_at(0.0);
                commands.entity(entity).insert(transform.to_transform());
            }
        }
    }
}

fn movement_system(query: Query<(&MovementMode, &mut Transform)>, time: Res<Time>) {
    for (mode, mut transform) in query {
        match mode {
            MovementMode::Velocity {
                linear_velocity,
                angular_velocity,
                ..
            } => {
                let scale_factor = 240.0 * time.delta_secs();
                transform.translation += scale_factor * linear_velocity.extend(0.0);
                transform.rotate_z(scale_factor * *angular_velocity);
            }
            MovementMode::Timeline(timeline) => {
                *transform = timeline.evaluate_at(time.elapsed_secs()).to_transform()
            }
            _ => {}
        }
    }
}