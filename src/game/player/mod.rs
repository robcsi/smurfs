mod components;
mod resources;
mod systems;

use bevy_asset_loader::prelude::*;
use systems::*;

use super::SimulationState;
use crate::AppState;

use bevy::prelude::*;
use resources::*;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app
            // On Enter State
            .add_systems(OnEnter(AppState::Game), spawn_player)
            .init_collection::<PlayerAssets>()
            // Systems
            .add_systems(
                Update,
                (
                    player_movement,
                    confine_player_movement,
                    flip_player,
                    animate_player,
                )
                    .run_if(in_state(AppState::Game).and(in_state(SimulationState::Running))),
            )
            .add_systems(
                Update,
                (enemy_hit_player, player_hit_star)
                    .run_if(in_state(AppState::Game).and(in_state(SimulationState::Running))),
            )
            // On Exit State
            .add_systems(OnExit(AppState::Game), despawn_player);
    }
}
