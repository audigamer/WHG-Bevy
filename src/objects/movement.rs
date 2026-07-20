use bevy::prelude::*;
use crate::common::components::MovementMode;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_movement)
            .add_systems(Update, movement_system);
    }
}

fn setup_movement(mut commands: Commands, query: Query<(Entity, &MovementMode)>) {
    for (entity, mode) in query {
        match mode {
            MovementMode::Static(transform) => {
                commands.entity(entity).insert(*transform);
            }
            MovementMode::Velocity {
                start,
                linear_velocity,
                angular_velocity
            } => {
                commands.entity(entity).insert(*start);
            }
            MovementMode::Timeline(_) => {
                // TODO: set transform to timeline transform at time 0
            }
        }
    }
}

fn movement_system(query: Query<(&MovementMode, &mut Transform)>) {
    for (mode, mut transform) in query {
        match mode {
            MovementMode::Velocity {
                start,
                linear_velocity,
                angular_velocity,
            } => {
                transform.translation += linear_velocity.extend(0.0);
                transform.rotate_z(*angular_velocity);
            }
            MovementMode::Timeline(_) => {}
            _ => {}
        }
    }
}