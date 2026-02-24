use rapier2d::prelude::*;
use crate::domain::{GameState, PhysicsEngine, Vector2};

pub struct RapierPhysicsAdapter {
    rigid_body_set: RigidBodySet,
    collider_set: ColliderSet,
    integration_parameters: IntegrationParameters,
    physics_pipeline: PhysicsPipeline,
    island_manager: IslandManager,
    broad_phase: BroadPhase,
    narrow_phase: NarrowPhase,
    impulse_joint_set: ImpulseJointSet,
    multibody_joint_set: MultibodyJointSet,
    ccd_solver: CCDSolver,

    // Handles to synchronize
    ball_handle: RigidBodyHandle,
    left_flipper_handle: RigidBodyHandle,
    right_flipper_handle: RigidBodyHandle,
}

impl RapierPhysicsAdapter {
    pub fn new() -> Self {
        let mut rigid_body_set = RigidBodySet::new();
        let mut collider_set = ColliderSet::new();

        // 1. Ball
        let rigid_body = RigidBodyBuilder::dynamic()
            .translation(vector![0.0, 5.0])
            .build();
        let ball_handle = rigid_body_set.insert(rigid_body);
        let collider = ColliderBuilder::ball(0.5).restitution(0.7).build();
        collider_set.insert_with_parent(collider, ball_handle, &mut rigid_body_set);

        // 2. Floor (Sensor for Game Over)
        // We actually want walls, but for tracer bullet, let's just make sure it falls.
        // Let's add walls so it doesn't fly away infinitely sideways.
        let wall_collider = ColliderBuilder::cuboid(10.0, 1.0)
            .translation(vector![0.0, -10.0])
            .build();
        collider_set.insert(wall_collider);

        // 3. Flippers (Kinematic bodies for now, controlled by rotation)
        let left_flipper_body = RigidBodyBuilder::kinematic_position_based()
            .translation(vector![-2.0, -5.0])
            .build();
        let left_flipper_handle = rigid_body_set.insert(left_flipper_body);
        let left_collider = ColliderBuilder::capsule_x(1.0, 0.2).build();
        collider_set.insert_with_parent(left_collider, left_flipper_handle, &mut rigid_body_set);

        let right_flipper_body = RigidBodyBuilder::kinematic_position_based()
            .translation(vector![2.0, -5.0])
            .build();
        let right_flipper_handle = rigid_body_set.insert(right_flipper_body);
        let right_collider = ColliderBuilder::capsule_x(1.0, 0.2).build();
        collider_set.insert_with_parent(right_collider, right_flipper_handle, &mut rigid_body_set);

        Self {
            rigid_body_set,
            collider_set,
            integration_parameters: IntegrationParameters::default(),
            physics_pipeline: PhysicsPipeline::new(),
            island_manager: IslandManager::new(),
            broad_phase: BroadPhase::new(),
            narrow_phase: NarrowPhase::new(),
            impulse_joint_set: ImpulseJointSet::new(),
            multibody_joint_set: MultibodyJointSet::new(),
            ccd_solver: CCDSolver::new(),
            ball_handle,
            left_flipper_handle,
            right_flipper_handle,
        }
    }
}

impl PhysicsEngine for RapierPhysicsAdapter {
    fn step(&mut self, state: &mut GameState, _dt: f32) {
        // 1. Sync State -> Physics (Inputs)
        // Apply flipper rotation
        let left_body = self.rigid_body_set.get_mut(self.left_flipper_handle).unwrap();
        let target_angle_left = if state.left_flipper.is_active { 0.5 } else { -0.5 };
        left_body.set_next_kinematic_rotation(Rotation::new(target_angle_left));
        // Note: Kinematic bodies need to be moved via velocity or next_position for correct collision response usually,
        // but set_next_kinematic_rotation works for position-based kinematics.

        let right_body = self.rigid_body_set.get_mut(self.right_flipper_handle).unwrap();
        let target_angle_right = if state.right_flipper.is_active { -0.5 } else { 0.5 };
        right_body.set_next_kinematic_rotation(Rotation::new(target_angle_right));

        // 2. Step Simulation
        let gravity = vector![0.0, -9.81];
        self.physics_pipeline.step(
            &gravity,
            &self.integration_parameters,
            &mut self.island_manager,
            &mut self.broad_phase,
            &mut self.narrow_phase,
            &mut self.rigid_body_set,
            &mut self.collider_set,
            &mut self.impulse_joint_set,
            &mut self.multibody_joint_set,
            &mut self.ccd_solver,
            Some(&mut QueryPipeline::new()),
            &(),
            &(),
        );

        // 3. Sync Physics -> State (Outputs)
        let ball_body = self.rigid_body_set.get(self.ball_handle).unwrap();
        let pos = ball_body.translation();
        state.ball.position = Vector2::new(pos.x, pos.y);

        let vel = ball_body.linvel();
        state.ball.velocity = Vector2::new(vel.x, vel.y);

        // Flipper angles for visualization
        let left_rot = self.rigid_body_set.get(self.left_flipper_handle).unwrap().rotation().angle();
        state.left_flipper.angle = left_rot;

        let right_rot = self.rigid_body_set.get(self.right_flipper_handle).unwrap().rotation().angle();
        state.right_flipper.angle = right_rot;

        // Check bounds
        if state.ball.position.y < -15.0 {
            state.is_game_over = true;
        }
    }
}
