use avian2d::prelude::*;
use bevy::prelude::*;

pub(crate) struct CarPlugin;

impl Plugin for CarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sprite_init)
            .add_systems(Update, (car_update, car_driving));
    }
}

#[derive(Bundle)]
pub struct CarBundle {
    pub sprite: Sprite,
    pub body: RigidBody,
    pub linear_velocity: LinearVelocity,
    pub angular_velocity: AngularVelocity,
    pub color: CarColor,
    pub mass: Mass,
    pub linear_damping: LinearDamping,
    pub state: CarStates,
    pub controls: CarControls,
}

impl Default for CarBundle {
    fn default() -> Self {
        Self {
            sprite: Sprite::default(),
            body: RigidBody::Dynamic,
            linear_velocity: LinearVelocity::ZERO,
            angular_velocity: AngularVelocity::ZERO,
            color: CarColor::Red,
            mass: Mass(50.0),
            linear_damping: LinearDamping(0.0),
            state: CarStates::default(),
            controls: CarControls::default(),
        }
    }
}

impl CarBundle {
    pub fn new(color: CarColor) -> Self {
        Self { color, ..default() }
    }
}

#[derive(Component)]
pub(crate) enum CarColor {
    Black,
    Blue,
    Green,
    Red,
    Yellow,
}
fn sprite_init(
    asset_server: Res<AssetServer>,
    mut query: Query<(&CarColor, &mut Sprite)>,
) {
    for (color, mut sprite) in &mut query {
        sprite.image = asset_server.load(format!(
            "map/tilesheets/entities/car_{}_1.png",
            match color {
                CarColor::Black => "black",
                CarColor::Blue => "blue",
                CarColor::Green => "green",
                CarColor::Red => "red",
                CarColor::Yellow => "yellow",
            }
        ));
    }
}

#[derive(Component)]
pub(crate) struct CarControls {
    pub gaz: f32,
    pub steering: f32,
    pub hand_brake: f32,
}

impl Default for CarControls {
    fn default() -> Self {
        Self {
            gaz: 0.0,
            steering: 0.0,
            hand_brake: 0.0,
        }
    }
}

#[derive(Component)]
pub(crate) struct CarStates {
    pub speed: f32,
    pub on_road: bool,
    pub turn_factor: f32,
    pub gaz_factor: f32,
    pub drift_factor: f32,
    pub max_speed: f32,
    pub damping_add: f32,
    pub brake: bool,
}

impl Default for CarStates {
    fn default() -> Self {
        Self {
            speed: 0.0,
            on_road: false,
            drift_factor: 0.95,
            gaz_factor: 800.0,
            turn_factor: 120.0,
            max_speed: 1000.0,
            damping_add: 0.0,
            brake: false,
        }
    }
}

fn car_update(mut cars: Query<&mut CarStates>) {
    for mut car in &mut cars {
        if car.on_road {
            car.max_speed = 1000.0;
            car.drift_factor = 0.95;
            car.damping_add = 0.0;
        } else {
            car.max_speed = 800.0;
            car.drift_factor = 0.99;
            car.damping_add = 2.0;
        }
    }
}

pub(crate) fn car_driving(
    time: Res<Time>,
    mut query: Query<(
        &CarControls,
        &Transform,
        &mut LinearVelocity,
        &mut AngularVelocity,
        &mut LinearDamping,
        &mut CarStates,
    )>,
) {
    for (
        controls,
        transform,
        mut linear_velocity,
        mut angular_velocity,
        mut linear_damping,
        mut car,
    ) in &mut query
    {
        let mut drift_factor = car.drift_factor;

        // Acceleration operations
        // Apply acceleration force in the vehicle's direction
        linear_velocity.0 += controls.gaz
            * car.gaz_factor
            * transform.up().truncate()
            * time.delta_secs();

        // Limit maximum vehicle speed
        linear_velocity.0 = linear_velocity.0.clamp_length_max(car.max_speed);

        // Engine brake
        // If no acceleration command is active, apply engine braking
        if controls.gaz == 0.0 {
            linear_damping.0 = 0.5;
        } else {
            linear_damping.0 = 0.0;
        }
        // Add additional damping based on the surface type
        linear_damping.0 += car.damping_add;

        // Forward and backward braking
        // Detect braking when input is opposite to a movement direction
        let brake = (controls.gaz < 0.0 && car.speed > 0.0)
            || (controls.gaz > 0.0 && car.speed < 0.0);
        if brake {
            linear_damping.0 = controls.gaz.abs() * 4.0;
        }
        car.brake = true;

        // Hand brake
        // Increase damping and drift factor to simulate stronger braking
        if controls.hand_brake > 0.0 {
            linear_damping.0 = controls.hand_brake * 5.0;
            drift_factor = 0.99;
        }

        // Calculate current vehicle speed
        car.speed = linear_velocity.0.dot(transform.up().truncate());

        // Steering operations
        // Minimum speed factor to prevent rotation while stationary
        let min_speed_factor = if car.speed.abs() > 25.0 { 1.0 } else { 0.0 };
        // Reverse factor for backward movement
        let reverse_factor = if car.speed > 0.0 { 1.0 } else { -1.0 };
        angular_velocity.0 = controls.steering
            * car.turn_factor
            * reverse_factor
            * min_speed_factor
            * time.delta_secs();

        // Lateral velocity calculation
        // Decompose velocity into a forward/backward component
        let forward_velocity = transform.up().truncate()
            * linear_velocity.0.dot(transform.up().truncate());

        // Decompose velocity into lateral component
        let right_velocity = transform.right().truncate()
            * linear_velocity.0.dot(transform.right().truncate());

        // Adjust lateral velocity according to the desired drift factor
        linear_velocity.0 = forward_velocity + right_velocity * drift_factor;

        // Round to 0.01
        // If velocity is very low, consider it zero to prevent sliding
        if linear_velocity.0.length() < 0.01 {
            linear_velocity.0 = Vec2::ZERO;
        }
    }
}
