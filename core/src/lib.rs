pub mod domain;
pub mod physics;

use wasm_bindgen::prelude::*;
use crate::domain::{GameState, GameCommand, PhysicsEngine};
use crate::physics::RapierPhysicsAdapter;

#[wasm_bindgen]
pub struct GameLoop {
    state: GameState,
    physics: RapierPhysicsAdapter,
}

#[wasm_bindgen]
impl GameLoop {
    pub fn new() -> GameLoop {
        GameLoop {
            state: GameState::new(),
            physics: RapierPhysicsAdapter::new(),
        }
    }

    pub fn get_state_json(&self) -> String {
        serde_json::to_string(&self.state).unwrap()
    }

    pub fn tick(&mut self, dt: f32) {
        self.physics.step(&mut self.state, dt);
    }

    pub fn handle_input(&mut self, is_left: bool, is_down: bool) {
        if is_left {
            self.state.left_flipper.is_active = is_down;
        } else {
             self.state.right_flipper.is_active = is_down;
        }
    }
}
