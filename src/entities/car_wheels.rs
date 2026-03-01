use avian2d::math::FRAC_PI_2;
use avian2d::prelude::*;
use bevy::prelude::*;

pub(crate) const WHEEL_FRONT: Vec2 = Vec2 { x: 34.0, y: -20.0 };
pub(crate) const WHEEL_BACK: Vec2 = Vec2 { x: 34.0, y: -110.0 };

#[derive(Component)]
pub struct CarWheel;

#[derive(Bundle)]
pub struct WheelBundle {
    pub collider: Collider,
    pub location: Transform,
    pub sensor: Sensor,
    pub wheel: CarWheel,
    pub colliding: CollidingEntities,
}

impl Default for WheelBundle {
    fn default() -> Self {
        Self {
            collider: Collider::capsule(10.0, 50.0),
            location: Transform::from_xyz(0.0, 45.0, 0.0)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
            sensor: Sensor,
            wheel: CarWheel,
            colliding: CollidingEntities::default(),
        }
    }
}

impl WheelBundle {
    pub fn new(position: Vec2) -> Self {
        Self {
            location: Transform::from_xyz(position.x, position.y, 0.0)
                .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
            ..default()
        }
    }
}
