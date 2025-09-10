use bevy::prelude::*;

#[derive(Event)]
pub struct GameOver {
    pub score: u32,
}

// Events
#[derive(Event)]
pub struct EnemyToEnemyCollisionEvent {
    pub entity1: Entity,
    pub entity2: Entity,
}
