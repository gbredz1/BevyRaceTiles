use avian2d::prelude::*;
use bevy::prelude::*;

use super::car::CarStates;
use super::car_wheels::CarWheel;

pub struct RoadPlugin;
impl Plugin for RoadPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_car_on_road);
    }
}

#[derive(Component)]
pub struct Road;

fn update_car_on_road(
    mut cars: Query<(&mut CarStates, &Children)>,
    wheels: Query<(&CarWheel, &CollidingEntities)>,
    roads: Query<Entity, With<Road>>,
) {
    for (mut car, children) in cars.iter_mut() {
        car.on_road = false;

        for child in children.iter() {
            let Ok((_, colliding)) = wheels.get(child) else {
                continue;
            };

            for road_entity in roads.iter() {
                if colliding.contains(&road_entity) {
                    car.on_road = true;
                }
            }
        }
    }
}
