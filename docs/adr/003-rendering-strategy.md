# ADR 003: Rendering Strategy (Three.js)

## Status
Accepted

## Context
A pinball game benefits from 3D visual cues (depth perception, camera angle, realistic lighting) even if the core logic is 2D. We need a high-performance rendering engine that runs in the browser and integrates well with our TypeScript shell.

## Decision
We will use **Three.js** (WebGL renderer).

*   **Rationale:**
    *   **3D Capabilities:** Provides robust scene graph, lighting, shadows, and materials out of the box.
    *   **Performance:** Can handle thousands of objects efficiently (e.g., multiball, particle effects).
    *   **Integration:** Easy to bind to the `GameState` (Core) via TypeScript types.
    *   **Community:** Largest JS 3D library ecosystem.

## Alternatives Considered
*   **PixiJS:** Excellent for 2D, but lacks native 3D lighting/materials. Would require custom shaders for a "3D look".
*   **Bevy (Rust):** A full-stack Rust game engine. While powerful, it would couple the rendering too tightly to the Rust logic, making the "JS/TS Shell" requirement harder to fulfill cleanly. We want a clear separation of concerns (Core vs. Shell).

## Consequences
*   **Pros:**
    *   **Visual Fidelity:** Easy to add shadows, post-processing, and 3D models.
    *   **Flexibility:** Can mix 2D UI (HTML overlay) with 3D scene.
*   **Cons:**
    *   **Asset Pipeline:** Need to manage 3D assets (textures, models) in the JS build pipeline.
    *   **Mapping:** Requires manual mapping of 2D physics coordinates (X, Y) to 3D world coordinates (X, Y, Z=0) and vice-versa.
