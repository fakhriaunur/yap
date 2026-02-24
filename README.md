# Pinball WASM (Rust + TypeScript + Three.js)

A high-performance web-based pinball game built with a **Functional Core, Imperative Shell (FCIS)** architecture.

## Architecture

This project strictly separates the pure game logic from the rendering and platform details.

*   **Functional Core (Rust):** The `pinball-core` crate contains the Domain Model, Physics Adapter (Rapier2D), and Game Rules. It compiles to WebAssembly.
*   **Imperative Shell (TypeScript):** The `pinball-web` app handles user input, rendering (Three.js), and the main game loop.

See [Architecture Documentation](docs/adr/001-fcis-architecture.md) for more details.

## Project Structure

*   `/core`: Rust crate (Business Logic & Physics).
*   `/web`: TypeScript/Vite application (UI & Rendering).
*   `/docs`: Architecture Decision Records (ADR) and DDD Maps.

## Development

### Prerequisites

1.  **Rust & Cargo:** Install via [rustup](https://rustup.rs/).
2.  **Node.js & npm:** Install via [nodejs.org](https://nodejs.org/).
3.  **wasm-pack:** Install via `curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh`.

### Installation

1.  Clone the repository:
    ```bash
    git clone <repo-url>
    cd pinball-wasm
    ```

2.  Install dependencies:
    ```bash
    cd web
    npm install
    ```

### Building & Running

1.  **Build the Core (WASM):**
    ```bash
    # From the root directory
    wasm-pack build core --target web
    ```

2.  **Run the Web App:**
    ```bash
    cd web
    npm run dev
    ```
    Open `http://localhost:5173` in your browser.

### Testing

*   **Run Core Tests (Rust):**
    ```bash
    cargo test
    ```
    This runs unit tests and **Property-Based Tests** (`proptest`) to verify game invariants (gravity, collisions).

## Key Technologies

*   **Language:** Rust (Core), TypeScript (Shell)
*   **Physics:** Rapier2D (via Adapter Pattern)
*   **Rendering:** Three.js
*   **Build Tool:** Vite, wasm-pack

## Documentation

*   [ADR 001: FCIS Architecture](docs/adr/001-fcis-architecture.md)
*   [ADR 002: Physics Engine Strategy](docs/adr/002-physics-engine.md)
*   [ADR 003: Rendering Strategy](docs/adr/003-rendering-strategy.md)
*   [DDD Context Map](docs/ddd/context-map.md)
*   [DDD Domain Model](docs/ddd/domain-model.md)
