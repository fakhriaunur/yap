import './style.css'
import * as THREE from 'three';
// @ts-ignore
import init, { GameLoop } from '../../core/pkg/pinball_core';

console.log("Three.js version:", THREE.REVISION);

// Catppuccin Mocha Palette
const C = {
    Base: 0x1e1e2e,
    Surface0: 0x313244,
    Text: 0xcdd6f4,
    Red: 0xf38ba8,
    Green: 0xa6e3a1,
    Blue: 0x89b4fa,
    Mauve: 0xcba6f7,
    Peach: 0xfab387,
    Rosewater: 0xf5e0dc,
};

document.querySelector<HTMLDivElement>('#app')!.innerHTML = `
  <div id="container">
    <canvas id="game-canvas"></canvas>
    <div id="overlay">
        <h1>Pinball WASM</h1>
        <p>Left/Right Arrows to Flip. Space to Pause.</p>
        <div id="score">Score: 0</div>
        <div id="lives">Lives: 3</div>
        <div id="status"></div>
        <div id="controls">
            <button id="btn-save">Save</button>
            <button id="btn-load">Load</button>
        </div>
    </div>
  </div>
`

async function main() {
    await init();
    console.log("WASM Initialized");

    const game = GameLoop.new();
    let isPaused = false; // Local pause flag for rendering loop control, though state has one too

    // Setup Three.js
    const canvas = document.getElementById('game-canvas') as HTMLCanvasElement;
    const renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
    renderer.setSize(window.innerWidth, window.innerHeight);
    renderer.shadowMap.enabled = true;

    const scene = new THREE.Scene();
    scene.background = new THREE.Color(C.Base);

    const camera = new THREE.PerspectiveCamera(45, window.innerWidth / window.innerHeight, 0.1, 100);
    camera.position.set(0, 10, 20); // Top-down angled view
    camera.lookAt(0, 0, 0);

    // Lights
    const ambientLight = new THREE.AmbientLight(0xffffff, 0.5);
    scene.add(ambientLight);
    const dirLight = new THREE.DirectionalLight(0xffffff, 1);
    dirLight.position.set(5, 10, 5);
    dirLight.castShadow = true;
    scene.add(dirLight);

    // Meshes
    // 1. Ball
    const ballGeometry = new THREE.SphereGeometry(0.5);
    const ballMaterial = new THREE.MeshStandardMaterial({ color: C.Red, roughness: 0.4 });
    const ballMesh = new THREE.Mesh(ballGeometry, ballMaterial);
    ballMesh.castShadow = true;
    scene.add(ballMesh);

    // 2. Floor
    const floorGeometry = new THREE.BoxGeometry(10, 1, 1);
    const floorMaterial = new THREE.MeshStandardMaterial({ color: C.Surface0 });
    const floorMesh = new THREE.Mesh(floorGeometry, floorMaterial);
    floorMesh.position.y = -10.0;
    floorMesh.receiveShadow = true;
    scene.add(floorMesh);

    // 3. Flippers
    const flipperGeometry = new THREE.CapsuleGeometry(0.2, 1, 4, 8);
    const flipperMaterial = new THREE.MeshStandardMaterial({ color: C.Green });

    const leftFlipperMesh = new THREE.Mesh(flipperGeometry, flipperMaterial);
    leftFlipperMesh.rotation.z = Math.PI / 2;
    leftFlipperMesh.castShadow = true;

    const rightFlipperMesh = new THREE.Mesh(flipperGeometry, flipperMaterial);
    rightFlipperMesh.rotation.z = Math.PI / 2;
    rightFlipperMesh.castShadow = true;

    const leftFlipperGroup = new THREE.Group();
    leftFlipperGroup.add(leftFlipperMesh);
    scene.add(leftFlipperGroup);

    const rightFlipperGroup = new THREE.Group();
    rightFlipperGroup.add(rightFlipperMesh);
    scene.add(rightFlipperGroup);

    // 4. Bumpers
    const bumperMeshes = new Map<number, THREE.Mesh>();
    const bumperGeometry = new THREE.CylinderGeometry(1, 1, 0.5, 32);
    const bumperMaterial = new THREE.MeshStandardMaterial({ color: C.Blue, emissive: C.Blue, emissiveIntensity: 0.2 });


    // Input Handling
    const keys = {
        ArrowLeft: false,
        ArrowRight: false,
        ArrowDown: false
    };

    window.addEventListener('keydown', (e) => {
        if (e.key === 'ArrowLeft') keys.ArrowLeft = true;
        if (e.key === 'ArrowRight') keys.ArrowRight = true;
        if (e.key === 'ArrowDown') keys.ArrowDown = true;

        // Handle Game Inputs
        game.handle_input(true, keys.ArrowLeft); // Sync Left Flipper
        game.handle_input(false, keys.ArrowRight); // Sync Right Flipper
    });

    window.addEventListener('keyup', (e) => {
        if (e.key === 'ArrowLeft') keys.ArrowLeft = false;
        if (e.key === 'ArrowRight') keys.ArrowRight = false;
        if (e.key === 'ArrowDown') keys.ArrowDown = false;
        game.handle_input(true, keys.ArrowLeft);
        game.handle_input(false, keys.ArrowRight);
    });

    // UI Persistence Buttons
    document.getElementById('btn-save')?.addEventListener('click', () => {
        const json = game.get_state_json();
        localStorage.setItem('pinball_save', json);
        alert('Game Saved!');
    });

    document.getElementById('btn-load')?.addEventListener('click', () => {
        const json = localStorage.getItem('pinball_save');
        if (json) {
            game.load_state_from_json(json);
            // alert('Game Loaded!');
        } else {
            alert('No save found.');
        }
    });


    // Game Loop
    const clock = new THREE.Clock();

    function animate() {
        requestAnimationFrame(animate);

        const dt = Math.min(clock.getDelta(), 0.1); // Cap dt
        game.tick(dt);

        const stateStr = game.get_state_json();
        const state = JSON.parse(stateStr);

        // Sync Visuals
        ballMesh.position.set(state.ball.position.x, state.ball.position.y, 0);

        // Flippers
        leftFlipperGroup.position.set(-2.0, -5.0, 0);
        leftFlipperGroup.rotation.z = state.left_flipper.angle;

        rightFlipperGroup.position.set(2.0, -5.0, 0);
        rightFlipperGroup.rotation.z = state.right_flipper.angle;

        // Bumpers
        if (state.bumpers) {
            for (const bumper of state.bumpers) {
                if (!bumperMeshes.has(bumper.id)) {
                    const mesh = new THREE.Mesh(bumperGeometry, bumperMaterial);
                    mesh.rotation.x = Math.PI / 2;
                    scene.add(mesh);
                    bumperMeshes.set(bumper.id, mesh);
                }
                const mesh = bumperMeshes.get(bumper.id)!;
                mesh.position.set(bumper.position.x, bumper.position.y, 0);
                mesh.scale.set(bumper.radius, 1, bumper.radius);
            }
        }

        // UI
        const scoreEl = document.getElementById('score');
        if (scoreEl) scoreEl.innerText = `Score: ${state.score}`;

        const livesEl = document.getElementById('lives');
        if (livesEl) livesEl.innerText = `Lives: ${state.lives}`;

        const statusEl = document.getElementById('status');
        if (statusEl) {
            if (state.status === "GameOver") {
                statusEl.innerText = "GAME OVER";
                statusEl.style.color = "#" + C.Red.toString(16);
            } else if (state.status === "Paused") {
                statusEl.innerText = "PAUSED";
                statusEl.style.color = "#" + C.Peach.toString(16);
            } else {
                statusEl.innerText = "";
            }
        }

        renderer.render(scene, camera);
    }

    animate();
}

main();
