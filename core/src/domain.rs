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
pub struct Bumper {
    pub id: u32,
    pub position: Vector2,
    pub score_value: u32,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum GameStatus {
    Playing,
    Paused,
    GameOver,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct GameState {
    pub ball: Ball,
    pub left_flipper: Flipper,
    pub right_flipper: Flipper,
    pub bumpers: Vec<Bumper>,
    pub score: u32,
    pub lives: u32,
    pub status: GameStatus,
    // Deprecate is_game_over in favor of status, but keep for now if needed or remove
    // Let's remove is_game_over since we have GameStatus::GameOver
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
            bumpers: vec![],
            score: 0,
            lives: 3,
            status: GameStatus::Playing,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum GameCommand {
    FlipperLeft(bool),  // true = pressed, false = released
    FlipperRight(bool),
    LaunchBall,
    Pause,
    Resume,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum CollisionEvent {
    BallHitBumper(u32), // Bumper ID
    BallLost,
}

pub trait PhysicsEngine {
    // Step function now returns a list of events that happened during the step
    fn step(&mut self, state: &mut GameState, dt: f32) -> Vec<CollisionEvent>;
}
