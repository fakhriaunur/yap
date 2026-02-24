// The "Outside-In" Test (London School)

// 1. Define the Scenario: "When a bumper is hit, the score should increase."
// 2. Mock the Physics Engine: It should report a collision.
// 3. Assert the State Change: The score should be higher.

use pinball_core::domain::{GameState, GameCommand, PhysicsEngine, CollisionEvent, Bumper, Vector2, GameStatus};
use pinball_core::GameLoop;
use std::cell::RefCell;

// Mock Physics Engine
struct MockPhysics {
    events_to_return: Vec<CollisionEvent>,
    step_called_count: RefCell<u32>,
}

impl MockPhysics {
    fn new(events: Vec<CollisionEvent>) -> Self {
        Self {
            events_to_return: events,
            step_called_count: RefCell::new(0),
        }
    }
}

impl PhysicsEngine for MockPhysics {
    fn step(&mut self, _state: &mut GameState, _dt: f32) -> Vec<CollisionEvent> {
        *self.step_called_count.borrow_mut() += 1;
        self.events_to_return.clone()
    }
}

#[test]
fn test_bumper_collision_increases_score() {
    // Arrange
    let mut game = GameLoop::new_with_engine(Box::new(MockPhysics::new(vec![
        CollisionEvent::BallHitBumper(1) // Bumper ID 1
    ])));

    // Add a bumper to the state manually using the helper method
    game.state_mut().bumpers.push(Bumper {
        id: 1,
        position: Vector2::new(0.0, 0.0),
        score_value: 100,
        radius: 1.0,
    });

    let initial_score = game.state().score;

    // Act
    game.tick(0.016); // Simulate one frame

    // Assert
    assert_eq!(game.state().score, initial_score + 100, "Score should increase by bumper value");
}

#[test]
fn test_ball_lost_decrements_lives() {
    // Arrange: Game starts with 3 lives
    let mut game = GameLoop::new_with_engine(Box::new(MockPhysics::new(vec![
        CollisionEvent::BallLost
    ])));
    game.state_mut().lives = 3;

    // Act
    game.tick(0.016);

    // Assert
    assert_eq!(game.state().lives, 2, "Lives should decrement when ball is lost");
}

#[test]
fn test_zero_lives_triggers_game_over() {
    // Arrange: Game with 1 life
    let mut game = GameLoop::new_with_engine(Box::new(MockPhysics::new(vec![
        CollisionEvent::BallLost
    ])));
    game.state_mut().lives = 1;

    // Act
    game.tick(0.016);

    // Assert
    assert_eq!(game.state().lives, 0);
    assert_eq!(game.state().status, GameStatus::GameOver, "Status should be GameOver when lives reach 0");
}

#[test]
fn test_tick_does_nothing_when_paused() {
    // Arrange
    let _mock_physics = Box::new(MockPhysics::new(vec![]));

    let mut game = GameLoop::new_with_engine(Box::new(MockPhysics::new(vec![
        CollisionEvent::BallHitBumper(1)
    ])));
    game.state_mut().bumpers.push(Bumper { id: 1, position: Vector2::new(0.0,0.0), score_value: 100, radius: 1.0 });

    // Set to Paused
    game.state_mut().status = GameStatus::Paused;
    let score_before = game.state().score;

    // Act
    game.tick(0.016);

    // Assert
    assert_eq!(game.state().score, score_before, "Score should not change when paused (physics step skipped)");
}

#[test]
fn test_save_load_game() {
    // Arrange
    let mut game = GameLoop::new();
    game.state_mut().score = 5000;
    game.state_mut().lives = 2;

    // Act
    let json = game.get_state_json();

    // Simulate new session
    let mut new_game = GameLoop::new();
    new_game.load_state_from_json(&json);

    // Assert
    assert_eq!(new_game.state().score, 5000);
    assert_eq!(new_game.state().lives, 2);
}
