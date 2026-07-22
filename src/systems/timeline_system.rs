use bevy::prelude::Transform;
use crate::common::components::Timeline;

impl Timeline {
    pub fn evaluate_at(&self, mut time: f32) -> Transform {
        let mut length = 0.0;

        // todo: make this looping and length logic customizable and less tacked on
        for delay in self.keyframe_durations_seconds.iter() {
            length += delay;
        }

        time %= length;

        for (i, &delay) in self.keyframe_durations_seconds.iter().enumerate() {
            time -= delay;
            if time <= 0.0 {
                return self.keyframe_transforms[i].clone();
            }
        }

        self.keyframe_transforms.last().unwrap().clone()
    }
}
