use bevy::ecs::query::QueryFilter;
use bevy::prelude::*;
use parry2d::math::Pose2;
use parry2d::shape::{Ball, Cuboid};

#[derive(Component, Clone)]
pub enum Collider {
    Ball(Ball),
    Cuboid(Cuboid),
}

impl Collider {
    pub fn rectangle(width: f32, height: f32) -> Self {
        Self::Cuboid(Cuboid::new(parry2d::math::Vector::new(width / 2.0, height / 2.0)))
    }

    pub fn circle(radius: f32) -> Self {
        Self::Ball(Ball::new(radius))
    }
}


pub fn check_overlap(
    transform_a: &GlobalTransform,
    collider_a: &Collider,
    transform_b: &GlobalTransform,
    collider_b: &Collider
) -> bool {

    let pos_a = transform_a.translation().truncate();
    let pos_b = transform_b.translation().truncate();

    let pose_a = Pose2::translation(pos_a.x, pos_a.y);
    let pose_b = Pose2::translation(pos_b.x, pos_b.y);

    let shape_a: &dyn parry2d::shape::Shape = match collider_a {
        Collider::Ball(b) => b,
        Collider::Cuboid(c) => c,
    };

    let shape_b: &dyn parry2d::shape::Shape = match collider_b {
        Collider::Ball(b) => b,
        Collider::Cuboid(c) => c,
    };

    parry2d::query::intersection_test(&pose_a, shape_a, &pose_b, shape_b).unwrap_or(false)
}


use parry2d::query::ShapeCastOptions;

pub fn shape_cast(
    pos_a: Vec2,
    direction: Vec2,
    max_distance: f32,
    collider_a: &Collider,
    pos_b: Vec2,
    collider_b: &Collider,
) -> Option<f32> {
    let pose_a = Pose2::translation(pos_a.x, pos_a.y);
    let pose_b = Pose2::translation(pos_b.x, pos_b.y);

    let dir_a = parry2d::math::Vector::new(direction.x, direction.y); // only directional
    // info for which way player is going, doesn't try to simulate velocities like a full
    // physics engine
    let vel_b = parry2d::math::Vector::ZERO; // ignore wall movements, shape cast only
    // considers the snapshot of the world in the current frame

    let shape_a: &dyn parry2d::shape::Shape = match collider_a {
        Collider::Ball(b) => b,
        Collider::Cuboid(c) => c,
    };

    let shape_b: &dyn parry2d::shape::Shape = match collider_b {
        Collider::Ball(b) => b,
        Collider::Cuboid(c) => c,
    };

    // Configure options: max time of impact is 1.0 (the full step size of this frame's movement)
    let options = ShapeCastOptions {
        max_time_of_impact: max_distance,
        target_distance: 0.0,
        stop_at_penetration: true,
        compute_impact_geometry_on_penetration: false,
    };

    if let Ok(Some(hit)) = parry2d::query::cast_shapes(
        &pose_a, dir_a, shape_a,
        &pose_b, vel_b, shape_b,
        options
    ) {
        Some(hit.time_of_impact)
    } else {
        None
    }
}


pub fn calculate_slide_movement<F: QueryFilter>(
    current_pos: Vec2,
    intended_movement: Vec2,
    entity_collider: &Collider,
    obstacle_query: &Query<(&Transform, &Collider), F>,
) -> Vec2 {
    let mut allowed_movement = intended_movement;
    const EPSILON: f32 = 0.05;

    // static check on X axis
    if intended_movement.x != 0.0 {
        let desired_distance = intended_movement.x.abs();
        let direction_x = Vec2::new(intended_movement.x.signum(), 0.0);

        for (obs_transform, obs_collider) in obstacle_query.iter() {
            if let Some(free_distance) = shape_cast(
                current_pos,
                direction_x,
                desired_distance,
                entity_collider,
                obs_transform.translation.truncate(),
                obs_collider,
            ) {
                // The available space is less than our step, clamp it
                let safe_distance = (free_distance - EPSILON).max(0.0);
                allowed_movement.x = direction_x.x * safe_distance;
            }
        }
    }

    // static check on Y axis (projected from the new X position)
    if intended_movement.y != 0.0 {
        let simulated_x_pos = current_pos + Vec2::new(allowed_movement.x, 0.0);
        let desired_distance = intended_movement.y.abs();
        let direction_y = Vec2::new(0.0, intended_movement.y.signum());

        for (obs_transform, obs_collider) in obstacle_query.iter() {
            if let Some(free_distance) = shape_cast(
                simulated_x_pos,
                direction_y,
                desired_distance,
                entity_collider,
                obs_transform.translation.truncate(),
                obs_collider,
            ) {
                let safe_distance = (free_distance - EPSILON).max(0.0);
                allowed_movement.y = direction_y.y * safe_distance;
            }
        }
    }

    allowed_movement
}