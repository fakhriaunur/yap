pub mod domain;
pub mod physics;

use wasm_bindgen::prelude::*;
use crate::domain::{GameState, GameCommand, PhysicsEngine, CollisionEvent, GameStatus, Bumper, Vector2};
use crate::physics::RapierPhysicsAdapter;

#[wasm_bindgen]
pub struct GameLoop {
    state: GameState,
    #[wasm_bindgen(skip)]
    pub physics: Box<dyn PhysicsEngine>,
}

#[wasm_bindgen]
impl GameLoop {
    pub fn new() -> GameLoop {
        let mut loop_inst = GameLoop {
            state: GameState::new(),
            physics: Box::new(RapierPhysicsAdapter::new()),
        };

        loop_inst.state.bumpers.push(Bumper {
             id: 1,
             position: Vector2::new(0.0, 2.0),
             score_value: 100,
             radius: 1.0,
        });

        loop_inst
    }

    pub fn get_state_json(&self) -> String {
        serde_json::to_string(&self.state).unwrap()
    }

    pub fn load_state_from_json(&mut self, json: &str) {
        if let Ok(new_state) = serde_json::from_str::<GameState>(json) {
            self.state = new_state;
            // Note: Physics engine might be out of sync if we load state.
            // Ideally we re-initialize physics from state here.
            // For MVP, we assume rigid bodies match.
        }
    }

    pub fn tick(&mut self, dt: f32) {
        if self.state.status != GameStatus::Playing {
            return;
        }

        let events = self.physics.step(&mut self.state, dt);

        for event in events {
            match event {
                CollisionEvent::BallHitBumper(bumper_id) => {
                    if let Some(bumper) = self.state.bumpers.iter().find(|b| b.id == bumper_id) {
                         self.state.score += bumper.score_value;
                    }
                },
                CollisionEvent::BallLost => {
                    if self.state.lives > 0 {
                        self.state.lives -= 1;
                        if self.state.lives == 0 {
                            self.state.status = GameStatus::GameOver;
                        }
                    }
                }
            }
        }
    }

    pub fn handle_input(&mut self, is_left: bool, is_down: bool) {
        if is_left {
            self.state.left_flipper.is_active = is_down;
        } else {
             self.state.right_flipper.is_active = is_down;
        }
    }
}

// Non-WASM constructor for testing with mock engines
impl GameLoop {
    pub fn new_with_engine(physics: Box<dyn PhysicsEngine>) -> Self {
         Self {
            state: GameState::new(),
            physics
        }
    }

    pub fn state_mut(&mut self) -> &mut GameState {
        &mut self.state
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }
}
