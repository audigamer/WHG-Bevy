use bevy::prelude::*;
use bevy_prototype_lyon::prelude::*;
use bevy_prototype_lyon::shapes;
use crate::common::components::{Anchor, MovementMode, Timeline};

//pub struct AnchorPlugin;

// impl Plugin for AnchorPlugin {
//     fn build(&self, app: &mut App) {
//         app.add_systems(Startup, spawn_);
//     }
// }


fn shape(size: f32) -> shapes::Rectangle {
    shapes::Rectangle {
        extents: Vec2::new(size, size),
        ..default()
    }
}


pub fn spawn_anchors_at(mut commands: Commands, timelines: Box<[Timeline]>) {
    for timeline in timelines {
        commands.spawn((
            Anchor,
            MovementMode::Timeline(timeline),
            ShapeBuilder::with(&shape(14.0))
                .fill(Color::srgb(1.0, 0.0, 1.0))
                .build()
        ));
    }
}