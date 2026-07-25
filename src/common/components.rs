use bevy::prelude::*;
use crate::systems::collision::Collider;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct PlayerWallCollider(pub Collider);

#[derive(Component)]
pub struct PlayerEnemyCollider(pub Collider);

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct Wall {
    #[allow(unused)]
    pub size: Vec2
}

#[derive(Eq, PartialEq, Clone, Copy)]
pub enum CheckpointType {
    Start, Checkpoint, Finish
}

#[derive(Component)]
pub struct Checkpoint {
    pub size: Vec2,
    pub checkpoint_type: CheckpointType
}
#[derive(Component)]
pub struct Anchor;


#[derive(Clone, Debug)]
pub struct Timeline {
    pub keyframe_durations_seconds: Box<[f32]>,
    pub keyframe_transforms: Box<[Transform2D]>,
    pub keyframe_easings: Box<[EaseFunction]>
}

#[derive(Copy, Clone, Debug)]
pub struct Transform2D {
    pub position: Vec2,
    pub z_index: f32,
    pub rotation: f32,
    pub scale: Vec2
}

impl Transform2D {
    pub fn to_transform(self) -> Transform {
        Transform {
            translation: self.position.extend(self.z_index),
            rotation: Quat::from_rotation_z(self.rotation.to_radians()),
            scale: self.scale.extend(1.0)
        }
    }
}


#[derive(Component, Clone, Debug)]
#[allow(dead_code)]
pub enum MovementMode {
    Velocity {
        start: Transform,
        linear_velocity: Vec2,
        angular_velocity: f32
    },
    Timeline(Timeline)
}