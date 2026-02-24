# ADR 004: Event-Driven Simulation

## Status
Accepted

## Context
As game rules become complex (Scoring, Missions, Lives), the `PhysicsEngine` needs to communicate with the `GameLogic` without tight coupling. The Logic needs to know *what* happened (Ball hit Bumper #1) but not *how* (Rapier narrow phase contact solver details).

## Decision
We will adopt an **Event-Driven** approach for the simulation step.

*   **Change:** The `PhysicsEngine::step` function signature changes from `fn step(&mut State, dt)` to `fn step(&mut State, dt) -> Vec<CollisionEvent>`.
*   **Events:** A `CollisionEvent` enum defines high-level domain events:
    *   `BallHitBumper(u32)`
    *   `BallLost`
*   **Handling:** The `GameLoop` consumes these events immediately after the step and applies rules (e.g., increment score, decrement lives).

## Consequences
*   **Pros:**
    *   **Decoupling:** Physics engine is a "black box" that emits events. Logic is pure reaction to events.
    *   **Testability:** We can write "London School" tests by mocking the `PhysicsEngine` to return specific events sequence (e.g., [BallHitBumper, BallLost]) and asserting on the resulting state changes.
*   **Cons:**
    *   **Allocation:** Returning a `Vec<Event>` every frame implies allocation. (Mitigated by reusing a buffer or using `SmallVec` if performance becomes critical).
