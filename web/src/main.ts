import './style.css'
import * as THREE from 'three';
// @ts-ignore
import init, { GameLoop } from '../../core/pkg/pinball_core';

console.log("Three.js version:", THREE.REVISION);

document.querySelector<HTMLDivElement>('#app')!.innerHTML = `
  <div id="container">
    <canvas id="game-canvas"></canvas>
    <div id="overlay">
        <h1>Pinball WASM</h1>
        <p>Left/Right Arrows to Flip</p>
        <div id="score">Score: 0</div>
        <div id="status"></div>
    </div>
  </div>
`

async function main() {
    await init();
    console.log("WASM Initialized");

    const game = GameLoop.new();

    // Setup Three.js
    const canvas = document.getElementById('game-canvas') as HTMLCanvasElement;
    const renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
    renderer.setSize(window.innerWidth, window.innerHeight);
    renderer.shadowMap.enabled = true;

    const scene = new THREE.Scene();
    scene.background = new THREE.Color(0x222222);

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

    // Meshes (Visuals for Domain Entities)
    const ballGeometry = new THREE.SphereGeometry(0.5);
    const ballMaterial = new THREE.MeshStandardMaterial({ color: 0xff0000 });
    const ballMesh = new THREE.Mesh(ballGeometry, ballMaterial);
    ballMesh.castShadow = true;
    scene.add(ballMesh);

    // Floor (Bounds)
    const floorGeometry = new THREE.BoxGeometry(10, 1, 1);
    const floorMaterial = new THREE.MeshStandardMaterial({ color: 0x555555 });
    const floorMesh = new THREE.Mesh(floorGeometry, floorMaterial);
    floorMesh.position.y = -10.0;
    scene.add(floorMesh);

    // Flippers
    const flipperGeometry = new THREE.CapsuleGeometry(0.2, 1, 4, 8);
    // Capsule in ThreeJS is Y-aligned by default. We might need to rotate it to match Rapier's X-aligned if we didn't account for it.
    // Rapier Capsule X: axis along X.
    // Let's assume we map position and rotation correctly.
    const flipperMaterial = new THREE.MeshStandardMaterial({ color: 0x00ff00 });

    const leftFlipperMesh = new THREE.Mesh(flipperGeometry, flipperMaterial);
    // Rotate geometry to lie on Z axis (which is usually horizontal in 2D top down if Y is up)
    // Wait, Rapier 2D: X is right, Y is up.
    // Three 3D: X right, Y up, Z depth.
    // So 2D plane is XY plane.
    // Rapier Capsule is X aligned.
    // Three Capsule is Y aligned.
    // So we need to rotate mesh 90 deg around Z.
    leftFlipperMesh.rotation.z = Math.PI / 2;
    scene.add(leftFlipperMesh);

    const rightFlipperMesh = new THREE.Mesh(flipperGeometry, flipperMaterial);
    rightFlipperMesh.rotation.z = Math.PI / 2;
    scene.add(rightFlipperMesh);

    // Pivot wrappers for flippers to handle rotation around specific points if needed?
    // Rapier handles body position/rotation. We just sync the mesh to the body.
    // But since the mesh needs local rotation to align with body axis, we put it in a group or just apply offset.
    // Simpler: The mesh is the visual representation of the body.
    // If Rapier body is at (x,y) with rot (r), we set Mesh at (x,y) with rot (r).
    // BUT, we pre-rotated the mesh geometry to align with the body's local axis? No, that applies inside the mesh.
    // Let's just create a Group for each flipper, put the mesh inside (rotated to match shape), and move the Group.

    const leftFlipperGroup = new THREE.Group();
    leftFlipperGroup.add(leftFlipperMesh);
    scene.add(leftFlipperGroup);

    const rightFlipperGroup = new THREE.Group();
    rightFlipperGroup.add(rightFlipperMesh);
    scene.add(rightFlipperGroup);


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

        // Left Flipper
        // Rapier: Position is center of mass.
        // Mesh: We put it in a group.
        leftFlipperGroup.position.set(-2.0, -5.0, 0); // Logic hardcoded in Rust for initial pos
        // Wait, dynamic/kinematic bodies move. We should read pos from state.
        // But our State struct currently only exposes `angle` for flippers, not position (assuming fixed pivot).
        // Let's check domain.rs...
        // struct Flipper { side, angle, is_active }
        // Ah, we assumed fixed position flippers in the State export.
        // For correct rendering, we should trust the predefined positions or expose them.
        // In Rust Rapier setup: Left at (-2, -5), Right at (2, -5).

        leftFlipperGroup.position.set(-2.0, -5.0, 0);
        leftFlipperGroup.rotation.z = state.left_flipper.angle;

        rightFlipperGroup.position.set(2.0, -5.0, 0);
        rightFlipperGroup.rotation.z = state.right_flipper.angle;

        // UI
        const scoreEl = document.getElementById('score');
        if (scoreEl) scoreEl.innerText = `Score: ${state.score}`;

        if (state.is_game_over) {
            const statusEl = document.getElementById('status');
            if (statusEl) statusEl.innerText = "GAME OVER";
        }

        renderer.render(scene, camera);
    }

    animate();
}

main();
