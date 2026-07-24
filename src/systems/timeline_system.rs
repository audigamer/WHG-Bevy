use bevy::prelude::*;
use crate::common::components::{Timeline, Transform2D};

impl Timeline {
    pub fn evaluate_at(&self, mut time: f32) -> Transform2D {
        let total_duration: f32 = self.keyframe_durations_seconds.iter().sum();
        if total_duration <= 0.0 || self.keyframe_transforms.len() == 1 {
            return self.keyframe_transforms[0];
        }

        time = time.rem_euclid(total_duration);



        for i in 1..self.keyframe_durations_seconds.len() {
            let duration = self.keyframe_durations_seconds[i];

            if time <= duration {
                let prev_idx = i - 1; // Previous keyframe (source)
                let curr_idx = i;     // Current keyframe (target)

                let raw_t = if duration > 0.0 { time / duration } else { 1.0 };

                let eased_t = match self.keyframe_easings.get(i) {
                    Some(easing) => easing.sample(raw_t).unwrap_or(raw_t),
                    None => raw_t,
                };

                return lerp_transform_2d(
                    &self.keyframe_transforms[prev_idx],
                    &self.keyframe_transforms[curr_idx],
                    eased_t,
                );
            }

            time -= duration;
        }

        *self.keyframe_transforms.last().unwrap()
    }
}


fn lerp_transform_2d(start: &Transform2D, end: &Transform2D, t: f32) -> Transform2D {
    let position = start.position.lerp(end.position, t);
    let z_index = end.z_index; // snap to the end z index, usually z indices don't change.
    let rotation = start.rotation + (end.rotation - start.rotation) * t;
    let scale = start.scale.lerp(end.scale, t);

    Transform2D {
        position, z_index, rotation, scale }
}