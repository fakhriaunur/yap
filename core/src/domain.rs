use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

impl Vector2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Ball {
    pub position: Vector2,
    pub velocity: Vector2,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum FlipperSide {
    Left,
    Right,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Flipper {
    pub side: FlipperSide,
    pub angle: f32,
    pub is_active: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct GameState {
    pub ball: Ball,
    pub left_flipper: Flipper,
    pub right_flipper: Flipper,
    pub score: u32,
    pub is_game_over: bool,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            ball: Ball {
                position: Vector2::new(0.0, 5.0),
                velocity: Vector2::new(0.0, 0.0),
                radius: 0.5,
            },
            left_flipper: Flipper {
                side: FlipperSide::Left,
                angle: 0.0,
                is_active: false,
            },
            right_flipper: Flipper {
                side: FlipperSide::Right,
                angle: 0.0,
                is_active: false,
            },
            score: 0,
            is_game_over: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum GameCommand {
    FlipperLeft(bool),  // true = pressed, false = released
    FlipperRight(bool),
    LaunchBall,
}

pub trait PhysicsEngine {
    fn step(&mut self, state: &mut GameState, dt: f32);
}
