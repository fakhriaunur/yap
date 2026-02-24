# ADR 001: Functional Core, Imperative Shell (FCIS)

## Status
Accepted

## Context
We are building a web-based pinball game where high performance (60FPS+) and correct physics are critical. The game logic (Core) needs to be deterministic, easy to test, and portable (WASM). The visualization (Shell) needs to be flexible (Three.js, PixiJS, or native DOM).

## Decision
We will adopt the **Functional Core, Imperative Shell (FCIS)** architecture.

*   **The Core (Rust/WASM):** Contains all game rules, physics simulation, and state management. It is a pure function: `update(State, Input) -> State`. It has no side effects (no DOM access, no audio API calls).
*   **The Shell (TypeScript):** Handles user input, rendering, and persistence. It calls the Core's `update` function and visualizes the returned state.

## Consequences
*   **Pros:**
    *   **Testability:** The core logic can be tested with property-based testing (`proptest`) without mocking browser APIs.
    *   **Portability:** The core can run on the server (for multiplayer/validation) or client.
    *   **Replayability:** Deterministic state updates allow for easy replay systems (just record inputs).
*   **Cons:**
    *   **Serialization Overhead:** Transferring state from Rust to JS every frame via JSON/Serialization can be costly if the state is huge. (Mitigated by using flat buffers or shared memory if needed later).
    *   **Complexity:** Requires strict discipline to keep the Core pure.
