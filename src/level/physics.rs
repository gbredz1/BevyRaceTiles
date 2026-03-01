use avian2d::prelude::*;
use bevy::prelude::*;
use bevy_ecs_tiled::prelude::*;
use tiled::PropertyValue;

use crate::entities::car::{CarBundle, CarColor};
use crate::entities::car_wheels::{WHEEL_BACK, WHEEL_FRONT, WheelBundle};
use crate::entities::checkpoint::Checkpoint;
use crate::entities::road::Road;
use crate::player::Player;

pub(crate) const ROAD_LAYER: LayerMask = LayerMask(1);
pub(crate) const WALL_LAYER: LayerMask = LayerMask(2);
pub(crate) const CHECK_LAYER: LayerMask = LayerMask(4);
pub(crate) const CAR_LAYER: LayerMask = LayerMask(8);

pub(crate) struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            TiledPhysicsPlugin::<TiledPhysicsAvianBackend>::default(),
            PhysicsPlugins::default(),
        ))
        .add_systems(Startup, setup)
        .add_systems(Update, on_collider_created);
    }
}

fn setup(mut gravity: ResMut<Gravity>) {
    gravity.0 = Vec2::ZERO;
}

pub(crate) fn on_collider_created(
    mut events: MessageReader<TiledEvent<ColliderCreated>>,
    mut commands: Commands,
    map_assets: Res<Assets<TiledMapAsset>>,
) {
    for event in events.read() {
        let collider_entity = event.origin;

        let properties = match event.event.source {
            TiledColliderSource::Object => {
                let Some(object) = event.get_object(&map_assets) else {
                    return;
                };
                let mut props = object.properties.clone();
                if let Some(layer) = event.get_layer(&map_assets) {
                    props.extend(layer.properties.clone());
                }
                props
            }
            TiledColliderSource::TilesLayer => {
                let Some(layer) = event.get_layer(&map_assets) else {
                    return;
                };
                layer.properties.clone()
            }
        };

        match properties.get("group") {
            // WALL
            Some(PropertyValue::IntValue(0)) => {
                commands.entity(collider_entity).insert((
                    RigidBody::Static,
                    CollisionLayers::new(WALL_LAYER, CAR_LAYER),
                ));
            }
            // ROAD
            Some(PropertyValue::IntValue(1)) => {
                commands.entity(collider_entity).insert((
                    Sensor,
                    CollisionLayers::new(ROAD_LAYER, CAR_LAYER),
                    Road,
                ));
            }
            // CHECKPOINT
            Some(PropertyValue::IntValue(2)) => {
                let value = match properties.get("value") {
                    Some(PropertyValue::IntValue(i)) => *i as usize,
                    _ => return,
                };
                commands.entity(collider_entity).insert((
                    Sensor,
                    CollisionEventsEnabled,
                    CollisionLayers::new(CHECK_LAYER, CAR_LAYER),
                    Checkpoint(value),
                ));
            }
            // CAR
            Some(PropertyValue::IntValue(3)) => {
                let car_color = match properties.get("color") {
                    Some(PropertyValue::StringValue(s)) => match s.as_str() {
                        "red" => CarColor::Red,
                        "yellow" => CarColor::Yellow,
                        "green" => CarColor::Green,
                        "blue" => CarColor::Blue,
                        "black" => CarColor::Black,
                        _ => return,
                    },
                    _ => return,
                };

                commands
                    .entity(collider_entity)
                    .insert((
                        CollisionLayers::new(
                            CAR_LAYER,
                            CAR_LAYER | WALL_LAYER | CHECK_LAYER | ROAD_LAYER,
                        ),
                        CarBundle::new(car_color),
                    ))
                    .with_children(|c| {
                        c.spawn(WheelBundle::new(WHEEL_FRONT));
                        c.spawn(WheelBundle::new(WHEEL_BACK));
                    });

                if properties.contains_key("player") {
                    commands.entity(collider_entity).insert(Player);
                }
            }
            _ => {
                warn!("unknown group for collider {:?}", collider_entity);
            }
        }
    }
}
