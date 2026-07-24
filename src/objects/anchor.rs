use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use bevy_prototype_lyon::shapes;
use crate::common::components::{Anchor, MovementMode, Timeline};


// fn shape(size: f32) -> shapes::Rectangle {
//     shapes::Rectangle {
//         extents: Vec2::new(size, size),
//         ..default()
//     }
// }


pub fn spawn_anchors_at(mut commands: Commands, timelines: Box<[Timeline]>) -> Vec<(Transform, Entity)> {
    let mut entities_initial_transforms: Vec<(Transform, Entity)> = vec![];
    for timeline in timelines {
        entities_initial_transforms.push((
            timeline.keyframe_transforms[0].to_transform(), // empty timeline is illegal
            commands.spawn((
                Anchor,
                MovementMode::Timeline(timeline),
                Visibility::default()
            )).id()
            )
        )
        
    }

    entities_initial_transforms
}