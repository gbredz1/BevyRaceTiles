pub(crate) mod ui;
pub(crate) mod ui_laps;

use crate::entities::car::{CarStates, car_driving};
use crate::player::Player;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::view::Hdr;

const BACKGROUND_COLOR: Color = Color::srgb(0.9, 0.9, 0.9);
const SCALE_MAX: f32 = 3.0;
const SCALE_MIN: f32 = 1.8;

pub(crate) struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((ui::UIPlugin, ui_laps::UILapsPlugin));

        app.add_systems(Startup, setup)
            .insert_resource(ClearColor(BACKGROUND_COLOR));

        app.add_systems(
            Update,
            (
                camera_follow
                    .after(TransformSystems::Propagate)
                    .after(car_driving),
                camera_scale.after(car_driving),
            ),
        );
    }
}

#[derive(Component)]
pub(crate) struct GameCamera;

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera::default(),
        Hdr,
        Tonemapping::None,
        Bloom {
            intensity: 0.01,
            ..default()
        },
        GameCamera,
    ));
}

fn camera_follow(
    transform_query: Query<&GlobalTransform, With<Player>>,
    mut camera_query: Query<&mut Transform, With<GameCamera>>,
) {
    let Ok(mut camera) = camera_query.single_mut() else {
        return;
    };
    let Ok(player_transform) = transform_query.single() else {
        return;
    };

    let player_transform = player_transform.compute_transform();
    camera.translation.x = player_transform.translation.x;
    camera.translation.y = player_transform.translation.y;
}

#[allow(clippy::type_complexity)]
fn camera_scale(
    time: Res<Time>,
    states_query: Query<&CarStates, With<Player>>,
    mut camera_query: Query<
        (&mut Transform, &mut Projection),
        (With<GameCamera>, Without<Player>),
    >,
) {
    let Ok(mut camera) = camera_query.single_mut() else {
        return;
    };

    let player_states = match states_query.single() {
        Ok(x) => x,
        Err(_) => return,
    };

    if let Projection::Orthographic(ref mut projection) = *camera.1 {
        let car_speed_percent =
            player_states.speed.abs() / player_states.max_speed;

        let scale = if car_speed_percent < 0.33 {
            SCALE_MIN - projection.scale
        } else if car_speed_percent < 0.66 {
            SCALE_MAX / 2.0 - projection.scale
        } else {
            SCALE_MAX - projection.scale
        };

        projection.scale += scale * time.delta_secs();
        projection.scale = projection.scale.clamp(SCALE_MIN, SCALE_MAX);
    }
}
