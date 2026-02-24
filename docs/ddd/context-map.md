# DDD Context Map & Bounded Contexts

## Strategic DDD

We have identified three primary **Bounded Contexts** for this project.

### 1. Game Core Context (Functional Core)
*   **Responsibility:** Enforces all game rules, calculates scoring, manages game state (Balls, Flippers, Lives), and orchestrates the physics simulation step.
*   **Ubiquitous Language:**
    *   `PinballTable`: The aggregate root containing all game entities.
    *   `Ball`: A dynamic entity with position, velocity, and radius.
    *   `Flipper`: A kinematic entity controlled by player input (Left/Right).
    *   `Bumper`: A static entity that adds score upon collision.
    *   `Mission`: A set of rules or targets to achieve for bonuses.
    *   `PhysicsEngine`: A port (interface) for the simulation service.

### 2. Infrastructure Context (Physics Adapter)
*   **Responsibility:** Adapts the Domain Model to the specific implementation of the physics engine (Rapier2D).
*   **Relationship:** Conforms to the `PhysicsEngine` port defined by the Core. (Dependency Inversion).

### 3. Presentation Context (Imperative Shell)
*   **Responsibility:** Captures user input, visualizes the game state, handles audio/UI feedback, and manages persistence (localStorage).
*   **Ubiquitous Language (UI):**
    *   `Renderer`: The Three.js scene manager.
    *   `InputHandler`: Maps keyboard events to `GameCommand`s.
    *   `GameLoop`: The browser's `requestAnimationFrame` loop.

---

## Context Map Diagram

```ascii
+---------------------------+       +---------------------------+
|                           |       |                           |
|   Presentation Context    |       |    Game Core Context      |
|     (JS/TS Shell)         |       |      (Rust Logic)         |
|                           |       |                           |
|   [Renderer]              |       |   [PinballTable]          |
|   [InputHandler]          |------>|   [Ball]                  |
|   [Persistence]           |       |   [Flipper]               |
|                           |       |   [Score]                 |
+---------------------------+       +-------------+-------------+
                                                  ^
                                                  | Port (PhysicsEngine)
                                                  |
                                    +-------------+-------------+
                                    |                           |
                                    |  Infrastructure Context   |
                                    |    (Physics Adapter)      |
                                    |                           |
                                    |   [RapierPhysicsAdapter]  |
                                    |   [RigidBodySet]          |
                                    |                           |
                                    +---------------------------+
```
