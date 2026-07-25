use bevy::app::App;
use bevy::prelude::*;
use bevy::prelude::ops::abs;
use crate::common::components::{Timeline, Transform2D};
use crate::common::layers::Layers;
use crate::objects::anchor::spawn_anchors_at;
use crate::objects::checkpoint::{spawn_checkpoints_at, ActiveSpawnPoint};
use crate::objects::wall::spawn_walls_at;
use crate::objects::enemy::spawn_enemies_at;
use crate::systems::edit1_parse::{get_wall_positions, get_enemies, get_anchors, Edit1Easing, get_checkpoints};

pub struct LoaderPlugin;

impl Plugin for LoaderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, parse_level_file);
    }
}


fn parse_level_file(commands: Commands, active_spawn_point: ResMut<ActiveSpawnPoint>) {
    let content = std::fs::read_to_string("assets/level.txt").unwrap();
    parse_edit1_level(content, commands, active_spawn_point);
}

fn parse_edit1_level(data_string: String, mut commands: Commands, active_spawn_point: ResMut<ActiveSpawnPoint>) {
    parse_edit1_walls(&data_string, commands.reborrow());
    let anchors = parse_edit1_anchors(&data_string, commands.reborrow());
    parse_edit1_enemies(&data_string, anchors, commands.reborrow());
    parse_edit1_checkpoints(&data_string, commands.reborrow(), active_spawn_point)
}

fn parse_edit1_checkpoints(data_string: &str, commands: Commands, active_spawn_point: ResMut<ActiveSpawnPoint>) {
    let data = get_checkpoints(data_string);
    let pos_size_type = data
        .into_iter()
        .map(|cp| {
            (Vec2::new(cp.pos_x, cp.pos_y), Vec2::new(cp.size_x, cp.size_y), cp.checkpoint_type)
        })
        .collect();
    spawn_checkpoints_at(commands, pos_size_type, active_spawn_point);
}

fn parse_edit1_walls(data_string: &str, commands: Commands) {
    let positions = get_wall_positions(&data_string);

    let pos_size = positions
        .into_iter()
        .map(|pos| {
            let size = Vec2 { x: 48.0, y: 48.0 };
            (Vec2::new(pos.x * 48.0 + 24.0, pos.y * -48.0 - 24.0), size)
        })
        .collect();
    spawn_walls_at(pos_size, commands)
}


fn parse_edit1_enemies(data_string: &str, anchors: Vec<(Transform, Entity)>, commands: Commands) {
    let enemies = get_enemies(&data_string);

    let positions = enemies.clone().into_iter()
        .map(|enemy| {
            Transform::from_xyz(enemy.pos_x / 32.0 * 48.0, enemy.pos_y / 32.0 * -48.0, Layers::ENEMY)
        })
        .collect();

    let parents = enemies.into_iter()
        .map(|enemy| {
            anchors.get(enemy.linked_to as usize) })
        .collect();

    spawn_enemies_at(positions, parents, commands);
}


fn parse_edit1_anchors(data_string: &str, commands: Commands) -> Vec<(Transform, Entity)> {
    let anchors = get_anchors(data_string);

    let anchor_configs: Vec<_> = anchors.into_iter().map(|anchor| {
        let base_z = 0.0;

        // TODO: check if erasing the first default keyframe causes a bug.
        // If it's fine, then first keyframe being 0.0 is a fundamental constraint of the keyframe.
        let mut durations = vec![];
        let mut transforms = vec![];
        let mut easings = vec![];

        let mut accumulated_rotation: f32 = 0.0;
        let mut iterations: i32 = 0;

        const EPSILON_DEGREES: f32 = 1.0;
        const ITERATION_LIMIT: i32 = 8; // the highest iterations a standard keyframe
        // will take to make a full circle is 8, because Edit1 allows rotations in
        // 45 degree increments only, and 360 / 45 = 8.

        let path_data_length = anchor.path_data.len();

        loop {
            for path in &anchor.path_data {
                accumulated_rotation += path.target_rotation;

                let target_transform = Transform2D {
                    position: Vec2::new(
                        path.target_x / 32.0 * 48.0,
                        path.target_y / 32.0 * -48.0
                    ),
                    z_index: base_z,
                    rotation: accumulated_rotation,
                    scale: Vec2::ONE,
                };

                //println!("accumulated rotation: {}", accumulated_rotation);


                let ease_fn = match path.easing {
                    Edit1Easing::Linear => EaseFunction::Linear,
                    Edit1Easing::SineIn => EaseFunction::SineIn,
                    Edit1Easing::SineOut => EaseFunction::SineOut,
                    Edit1Easing::SineInOut => EaseFunction::SineInOut,
                };

                durations.push(path.time_seconds);
                transforms.push(target_transform);
                easings.push(ease_fn);

                if path.delay_seconds > 0.0 {
                    durations.push(path.delay_seconds);
                    transforms.push(target_transform);
                    easings.push(EaseFunction::Linear);
                }
            }

            if abs(accumulated_rotation % 360.0) < EPSILON_DEGREES
                    || iterations > ITERATION_LIMIT * path_data_length as i32 {
                break;
            } else {
                durations.push(0.0);
                transforms.push(*transforms.last().unwrap());
                easings.push(EaseFunction::Linear);
                iterations += 1;
            }
        }


        let timeline = Timeline {
            keyframe_durations_seconds: durations.into_boxed_slice(),
            keyframe_transforms: transforms.into_boxed_slice(),
            keyframe_easings: easings.into_boxed_slice(),
        };

        timeline
    })
        .collect();

    spawn_anchors_at(commands, anchor_configs.clone().into_boxed_slice())
}