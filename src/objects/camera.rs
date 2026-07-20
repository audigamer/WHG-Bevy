use bevy::camera::ScalingMode;
use bevy::prelude::*;
use crate::common::components::Player;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera)
            .add_systems(Update, smooth_camera_follow);
    }
}

const RES_X: f32 = 1280.0;
const RES_Y: f32 = 720.0;
pub fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        // Transform::from_xyz(RES_X / 2.0, -RES_Y / 2.0, 0.0)
    )).insert(Projection::from(OrthographicProjection {
        scaling_mode: ScalingMode::AutoMin {
            min_width: RES_X,
            min_height: RES_Y,
        },
        ..OrthographicProjection::default_2d()
    }));
}


const CAMERA_DECAY_RATE: f32 = 5.0;

fn smooth_camera_follow(
    player_query: Query<&Transform, With<Player>>,
    mut camera_query: Query<&mut Transform, (With<Camera2d>, Without<Player>)>,
    time: Res<Time>,
) {
    let player_transform = player_query.single().unwrap();

    let mut camera_transform = camera_query.single_mut().unwrap();


    let target = Vec3::new(
        player_transform.translation.x,
        player_transform.translation.y,
        camera_transform.translation.z, // keep the camera's original Z depth
    );

    camera_transform.translation.smooth_nudge(
        &target,
        CAMERA_DECAY_RATE,
        time.delta_secs(),
    );
}