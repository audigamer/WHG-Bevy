use bevy::prelude::Transform;
use crate::common::components::Timeline;

impl Timeline {
    pub fn evaluate_at(&self, mut time: f32) -> Transform {
        for (i, &delay) in self.keyframe_durations_seconds.iter().enumerate() {
            time -= delay;
            if time <= 0.0 {
                return self.keyframe_transforms[i].clone();
            }
        }

        // If the requested time is longer than the whole animation, just clamp to the last frame.
        self.keyframe_transforms.last().unwrap().clone()
    }
}
