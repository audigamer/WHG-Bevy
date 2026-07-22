use bevy::prelude::*;
use crate::common::components::Timeline;

impl Timeline {
    pub fn evaluate_at(&self, mut time: f32) -> Transform {
        let total_duration: f32 = self.keyframe_durations_seconds.iter().sum();
        if total_duration <= 0.0 || self.keyframe_transforms.len() == 1 {
            return self.keyframe_transforms[0];
        }

        time = time.rem_euclid(total_duration);



        for i in 0..self.keyframe_durations_seconds.len() {
            let duration = self.keyframe_durations_seconds[i];

            if time <= duration {
                // Next keyframe wraps around if at the end of the list
                let next_idx = (i + 1) % self.keyframe_transforms.len();

                let raw_t = if duration > 0.0 { time / duration } else { 1.0 };

                let eased_t = match self.keyframe_easings.get(i) {
                    Some(easing) => easing.sample(raw_t).unwrap_or(0.0),
                    None => raw_t,
                };

                // return self.keyframe_transforms[i].lerp(
                //     &self.keyframe_transforms[next_idx],
                //     eased_t,
                // );

                return lerp_transform_2d(
                    &self.keyframe_transforms[i],
                    &self.keyframe_transforms[next_idx],
                    eased_t
                );
            }

            time -= duration;
        }

        *self.keyframe_transforms.last().unwrap()
    }
}


fn lerp_transform_2d(start: &Transform, end: &Transform, t: f32) -> Transform {
    let translation_2d = start.translation.xy().lerp(end.translation.xy(), t);

    let start_angle = start.rotation.to_euler(EulerRot::ZYX).0;
    let end_angle = end.rotation.to_euler(EulerRot::ZYX).0;
    let interpolated_angle = start_angle + (end_angle - start_angle) * t;

    let scale_2d = start.scale.xy().lerp(end.scale.xy(), t);

    Transform {
        translation: translation_2d.extend(start.translation.z),
        rotation: Quat::from_rotation_z(interpolated_angle),
        scale: scale_2d.extend(start.scale.z),
    }
}