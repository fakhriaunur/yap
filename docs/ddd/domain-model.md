# DDD Domain Model

## Core Domain: Pinball Game

### 1. Ubiquitous Language (Domain Events & Entities)

The game is modeled using strict DDD patterns.

#### **Aggregates**

*   **PinballTable (Root Aggregate):** Represents the entire physical simulation space. It holds all `Ball`s, `Flipper`s, `Bumper`s, and `Score`. It orchestrates the physics simulation step and manages `GameOver` conditions.
    *   **Invariants:** A table must always have at least one flipper and bounds. The ball count cannot exceed `max_balls`.

#### **Entities**

*   **Ball:** A dynamic object with `position` (Vector2), `velocity` (Vector2), and `radius` (f32). It is controlled primarily by the physics engine but owns its identity.
*   **Flipper:** A kinematic object with `side` (Left/Right), `angle` (f32), and `is_active` (bool). It is controlled directly by player input.
*   **Bumper:** A static object with `position` and `score_value`. Colliding with it adds points.

#### **Value Objects**

*   **Vector2:** An immutable 2D vector (x, y). Used for all positions and velocities.
*   **Score:** An immutable integer wrapper that prevents negative scores and handles multipliers.
*   **GameState:** A snapshot of the entire simulation at a specific tick. It is immutable (returned by `update`).
    *   `score`: Current score.
    *   `lives`: Remaining balls (Lives).
    *   `status`: Current status (`Playing`, `Paused`, `GameOver`).

#### **Ports (Interfaces)**

*   **PhysicsEngine:** The interface for the physics simulation service.
    *   `step(&mut State, dt) -> Vec<CollisionEvent>`: Advances the simulation by `dt` seconds and returns events.

#### **Domain Events**

*   **CollisionEvent:** Represents significant physical interactions.
    *   `BallHitBumper(id)`
    *   `BallLost`

### 2. Tactical Patterns

#### **Functional Core (Immutability)**

The core logic is designed as a pure function:

```rust
fn update(state: GameState, input: GameCommand) -> GameState
```

However, for performance reasons (avoiding full state cloning every frame), we use a mutable reference pattern internally (`&mut State`), but the *public API* behaves functionally (input -> output).

#### **Dependency Inversion**

The Core defines the `PhysicsEngine` trait. The Infrastructure implementation (`RapierPhysicsAdapter`) implements it. The Shell injects the adapter into the Core at runtime (or compiles it in via static dispatch for WASM performance).
