// use bevy::prelude::*;
// use std::time::Duration;
// 
// // 1. The Prelude pulls in AnimationBuilderExt, IntoTarget, Repeat, and EaseKind (as seen in your images)
// use bevy_tween::prelude::*;
// // 2. The new 0.12 Combinator API relies on functional chaining
// use bevy_tween::combinator::{tween, parallel, AnimationCommands};
// use bevy_tween::interpolate::{translation, rotation, scale};
// 
// use crate::common::components::Anchor;
// 
// /// A pure, engine-native representation of a sequencer step.
// pub struct MovementStep {
//     pub target_transform: Transform,
//     pub duration: Duration,
//     pub delay: Duration,
//     pub ease: EaseKind, // Updated to 0.12's EaseKind
// }
// 
// pub fn spawn_anchors_at(
//     anchor_configs: Vec<(Transform, Vec<MovementStep>)>,
//     mut commands: Commands
// ) {
//     for (base_transform, paths) in anchor_configs {
//         // Spawn the base anchor and hold onto its EntityCommands
//         let mut entity_cmds = commands.spawn((
//             Anchor,
//             base_transform,
//         ));
// 
//         let target_entity = entity_cmds.id();
// 
//         // In 0.12, a "combinator" is just a closure that takes the animation commands 
//         // and a mutable timeline cursor (Duration). We build a custom one to dynamically
//         // handle our Vec of paths without needing hardcoded tuples.
//         let build_dynamic_sequence = move |anim_cmd: &mut AnimationCommands, time: &mut Duration| {
//             let mut current_transform = base_transform;
// 
//             for step in paths {
//                 // 1. Gaps/Delays: Simply push the timeline cursor forward before inserting the next tween.
//                 *time += step.delay;
// 
//                 let step_dur = step.duration;
//                 let end_transform = step.target_transform;
// 
//                 // 2. Parallel Combinator: Executes Translation, Rotation, and Scale simultaneously.
//                 // We immediately invoke the returned closure with (anim_cmd, time) to insert it into the timeline.
//                 parallel((
//                     tween(
//                         step_dur,
//                         step.ease,
//                         target_entity.into_target().with(translation(
//                             current_transform.translation,
//                             end_transform.translation,
//                         )),
//                     ),
//                     tween(
//                         step_dur,
//                         step.ease,
//                         target_entity.into_target().with(rotation(
//                             current_transform.rotation,
//                             end_transform.rotation,
//                         )),
//                     ),
//                     tween(
//                         step_dur,
//                         step.ease,
//                         target_entity.into_target().with(scale(
//                             current_transform.scale,
//                             end_transform.scale,
//                         )),
//                     ),
//                 ))(anim_cmd, time);
// 
//                 // Advance tracking for the next iteration
//                 current_transform = end_transform;
//             }
//         };
// 
//         // 3. Attach the animation builder to the entity
//         // Uses `AnimationBuilderExt` and `Repeat` enum (both visible in your prelude images)
//         entity_cmds.animation()
//             .repeat(Repeat::Infinitely)
//             .insert(build_dynamic_sequence);
//     }
// }