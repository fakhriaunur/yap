use proptest::prelude::*;
use pinball_core::domain::{GameState, };
use pinball_core::GameLoop;

// Since we cannot easily import structs from lib.rs if they are not pub mod, we might need to adjust lib.rs visibility.
// For now, let's assume we can test GameLoop logic.

// However, GameLoop structs are defined in lib.rs which is a cdylib.
// Testing cdylib is tricky. Usually we make it a rlib too. Cargo.toml has crate-type = ["cdylib", "rlib"] so we are good.

// Property: "Ball velocity y should decrease over time due to gravity (if not hitting anything)"
proptest! {
    #[test]
    fn test_gravity_always_pulls_down(_start_y in -100.0f32..100.0f32, dt in 0.01f32..0.1f32) {
        let mut game = GameLoop::new();
        // Access internal state? We need to expose it or parse JSON.
        // Let's rely on JSON for black-box testing the WASM interface.

        let initial_json = game.get_state_json();
        let initial_state: GameState = serde_json::from_str(&initial_json).unwrap();

        game.tick(dt);

        let final_json = game.get_state_json();
        let final_state: GameState = serde_json::from_str(&final_json).unwrap();

        // Velocity Y should decrease (become more negative)
        assert!(final_state.ball.velocity.y < initial_state.ball.velocity.y);
    }

    #[test]
    fn test_game_over_condition(dt in 0.01f32..0.1f32) {
         let mut game = GameLoop::new();
         // Simulate falling for a long time
         for _ in 0..1000 {
             game.tick(dt);
         }

         let final_json = game.get_state_json();
         let final_state: GameState = serde_json::from_str(&final_json).unwrap();

         if final_state.ball.position.y < -15.0 {
             assert!(final_state.is_game_over);
         }
    }
}
