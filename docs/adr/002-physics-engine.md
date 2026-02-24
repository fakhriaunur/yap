# ADR 002: Physics Engine Strategy (Rapier2D)

## Status
Accepted

## Context
A pinball game requires robust collision detection (balls bouncing off bumpers, flippers moving fast), continuous collision detection (CCD) to prevent tunneling, and stability. We also need to demonstrate Domain-Driven Design (DDD) principles, specifically "Impurity" separation.

## Decision
We will use **Rapier2D** as the underlying physics engine but **hide it behind a `PhysicsEngine` trait (Port)** in the Core.

*   **Rapier2D:** A high-performance Rust physics engine. It supports CCD, rigid bodies, and joints, which are perfect for pinball.
*   **Abstraction Layer:** The Core logic (Domain Entities) will not depend directly on Rapier types (`RigidBody`, `Collider`). Instead, it will interact with a `PhysicsEngine` interface (`step(&mut State, dt)`).
*   **Adapter Pattern:** A `RapierPhysicsAdapter` struct will bridge the gap. It translates Domain Entity state (e.g., Flipper Angle) into Rapier Physics state (Rigid Body rotation) before the simulation step, and syncs the results back afterwards.

## Consequences
*   **Pros:**
    *   **Decoupling:** We can swap Rapier for another engine (e.g., Box2D, custom solver) without changing game rules.
    *   **Testability:** We can mock the `PhysicsEngine` trait in unit tests to verify game logic (scoring, mission triggers) without running a full simulation.
    *   **Performance:** Rapier is highly optimized for WASM.
*   **Cons:**
    *   **Synchronization Overhead:** Copying data between Domain Entities and Physics Objects every frame adds CPU cycles. (Accepted for the architectural cleanliness and flexibility).
    *   **Complexity:** Requires maintaining two representations of the world (Domain Model vs. Physics Model).
