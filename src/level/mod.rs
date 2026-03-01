pub(crate) mod physics;

use bevy::prelude::*;
use bevy_ecs_tiled::prelude::*;
use core::panic;
use tiled::PropertyValue;

pub(crate) struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((TiledPlugin::default(), physics::PhysicsPlugin))
            .add_systems(Startup, setup)
            .init_resource::<LevelProperties>()
            .add_observer(map_created);
    }
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let map_handle: Handle<TiledMapAsset> = asset_server.load("map/level0.tmx");
    commands.spawn((TiledMap(map_handle), TilemapRenderSettings::default()));
}

#[derive(Resource, Default, Debug)]
pub(crate) struct LevelProperties {
    pub checkpoints: u32,
    pub laps: u32,
}

fn map_created(
    trigger: On<TiledEvent<MapCreated>>,
    map_asset: Res<Assets<TiledMapAsset>>,
    mut level_properties: ResMut<LevelProperties>,
) {
    let Some(map) = trigger.event().get_map(&map_asset) else {
        return;
    };

    level_properties.checkpoints = match map.properties.get("checkpoints") {
        Some(&PropertyValue::IntValue(i)) => i as u32,
        None | Some(_) => {
            panic!("error loading checkpoints properties")
        }
    };

    level_properties.laps = match map.properties.get("laps") {
        Some(&PropertyValue::IntValue(i)) => i as u32,
        None | Some(_) => {
            panic!("error loading checkpoints properties")
        }
    };
}
