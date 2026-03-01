use avian2d::prelude::*;
use bevy::prelude::*;

use super::car::CarStates;

pub(crate) struct CheckpointPlugin;

impl Plugin for CheckpointPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, checkpoint);
        app.add_message::<CheckpointMessage>();
    }
}

#[derive(Message, Debug)]
pub(crate) struct CheckpointMessage {
    pub car: Entity,
    pub checkpoint: usize,
}

#[derive(Component, Debug)]
pub(crate) struct Checkpoint(pub usize);

fn checkpoint(
    mut collision_events: MessageReader<CollisionStart>,
    cars: Query<&mut CarStates>,
    checkpoints: Query<&Checkpoint>,
    mut event_writer: MessageWriter<CheckpointMessage>,
) {
    for event in collision_events.read() {
        let entity_a = event.collider1;
        let entity_b = event.collider2;

        let (car, checkpoint) = match (
            (cars.contains(entity_a), checkpoints.get(entity_b)),
            (cars.contains(entity_b), checkpoints.get(entity_a)),
        ) {
            ((true, Ok(checkpoint)), _) => (entity_a, checkpoint),
            (_, (true, Ok(checkpoint))) => (entity_b, checkpoint),
            _ => continue,
        };

        event_writer.write(CheckpointMessage {
            car,
            checkpoint: checkpoint.0,
        });

        debug!("checkpoint event: {:?} x {:?}", car, checkpoint);
    }
}
