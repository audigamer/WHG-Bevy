// use std::time::Duration;
// use bevy::app::App;
// use bevy::prelude::*;
// use crate::common::layers::Layers;
// use crate::objects::anchor::{spawn_anchors_at, MovementStep};
// use crate::objects::wall::spawn_walls_at;
// use crate::objects::enemy::spawn_enemies_at;
// use crate::systems::edit1_parse::{get_wall_positions, get_enemies, get_anchors, Edit1Easing};
//
// pub struct LoaderPlugin;
//
// impl Plugin for LoaderPlugin {
//     fn build(&self, app: &mut App) {
//         app.add_systems(Startup, parse_level_file);
//     }
// }
//
//
// fn parse_level_file(commands: Commands) {
//     let content = std::fs::read_to_string("assets/level.txt").unwrap();
//     parse_edit1_level(content, commands)
// }
//
// fn parse_edit1_level(data_string: String, mut commands: Commands) {
//     parse_edit1_walls(&data_string, commands.reborrow());
//     parse_edit1_enemies(&data_string, commands.reborrow());
//     parse_edit1_anchors(&data_string, commands);
// }
//
// fn parse_edit1_walls(data_string: &str, commands: Commands) {
//     let positions = get_wall_positions(&data_string);
//
//     let pos_size = positions
//         .into_iter()
//         .map(|pos| {
//             let size = Vec2 { x: 48.0, y: 48.0 };
//             (Vec2::new(pos.x * 48.0 + 24.0, pos.y * -48.0 - 24.0), size)
//         })
//         .collect();
//     spawn_walls_at(pos_size, commands)
// }
//
//
// fn parse_edit1_enemies(data_string: &str, commands: Commands) {
//     let enemies = get_enemies(&data_string);
//
//     let positions = enemies.into_iter()
//         .map(|enemy| {
//             Transform::from_xyz(enemy.pos_x / 32.0 * 48.0, enemy.pos_y / 32.0 * -48.0, Layers::ENEMY)
//         })
//         .collect();
//
//     spawn_enemies_at(positions, commands);
// }
//
//
// fn parse_edit1_anchors(data_string: &str, commands: Commands) {
//     let anchors = get_anchors(&data_string);
//
//     let anchor_configs = anchors.into_iter()
//         .map(|anchor| {
//             let base_z = Layers::ANCHOR;
//
//             let base_transform = Transform::from_xyz(
//                 anchor.pos_x / 32.0 * 48.0,
//                 anchor.pos_y / 32.0 * -48.0,
//                 base_z,
//             );
//
//             let mapped_paths: Vec<MovementStep> = anchor.path_data.into_iter()
//                 .map(|path| {
//                     let ease_fn = match path.easing {
//                         Edit1Easing::Linear => EaseFunction::Linear,
//                         Edit1Easing::SineIn => EaseFunction::SineIn,
//                         Edit1Easing::SineOut => EaseFunction::SineOut,
//                         Edit1Easing::SineInOut => EaseFunction::SineInOut,
//                     };
//
//                     MovementStep {
//                         target_transform: Transform {
//                             translation: Vec3::new(
//                                 path.target_x / 32.0 * 48.0,
//                                 path.target_y / 32.0 * -48.0,
//                                 base_z,
//                             ),
//                             // Inject defaults for fields the legacy parser doesn't provide
//                             rotation: Quat::IDENTITY,
//                             scale: Vec3::ONE,
//                         },
//                         duration: Duration::from_secs_f32(path.time_seconds),
//                         delay: Duration::from_secs_f32(path.delay_seconds),
//                         ease: ease_fn,
//                     }
//                 })
//                 .collect();
//
//             (base_transform, mapped_paths)
//         })
//         .collect();
//
//     spawn_anchors_at(anchor_configs, commands);
// }