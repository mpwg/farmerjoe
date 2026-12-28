// SPDX-License-Identifier: AGPL-3.0-or-later
use super::Camera;
use crate::draw::{Canvas, WHITE};
use anyhow::{Result, ensure};
use glam::{FloatExt, Vec2, vec2};
use serde::Deserialize;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Joe {
    pub size: Vec2,
    views: [View; 5],
    head_at: Vec2,
    head_size: Vec2,
    torso_at: Vec2,
    torso_size: Vec2,
    leg: String,
    hip_at: Vec2,
    leg_width: f32,
    boot: String,
    boot_size: Vec2,
    ankle_lift: f32,
    arm: String,
    arm_size: Vec2,
    carry_size: f32,
    carry_offset: Vec2,
    stride: f32,
    stance: f32,
    turn_margin: f32,
    start_seconds: f32,
    stop_seconds: f32,
    step_reach: Vec2,
    step_lift: f32,
    arm_swing: f32,
    bob: f32,
    sway: f32,
    breath_seconds: f32,
    breath_lift: f32,
}

// South, southeast, east, northeast, north. Western views are reflected.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct View {
    head: String,
    torso: String,
    feet: [Vec2; 2],
    shoulders: [Vec2; 2],
}

#[derive(Clone, Copy, Default)]
struct Gait {
    phase: f32,
    weight: f32,
    breath: f32,
}

#[derive(Default)]
pub(super) struct JoeAnimation {
    facing: usize,
    previous: Gait,
    current: Gait,
}

impl JoeAnimation {
    pub fn advance(&mut self, rig: &Joe, delta: Vec2, speed: f32, dt: f32) {
        let distance = delta.length();
        if distance > 0. {
            let angle = delta.x.atan2(delta.y);
            let heading = self.facing as f32 * FRAC_PI_4;
            let turn = (angle - heading + PI).rem_euclid(TAU) - PI;
            if turn.abs() > FRAC_PI_4 * 0.5 + rig.turn_margin {
                self.facing = ((angle / FRAC_PI_4).round() as i32).rem_euclid(8) as usize;
            }
        }

        self.previous = Gait {
            phase: self.current.phase.fract(),
            breath: self.current.breath.fract(),
            ..self.current
        };
        let weight = (distance / (speed * dt)).clamp(0., 1.).sqrt();
        self.current = Gait {
            phase: self.previous.phase + distance / rig.stride,
            breath: self.previous.breath + dt / rig.breath_seconds,
            weight: self.previous.weight
                + (weight - self.previous.weight)
                    .clamp(-dt / rig.stop_seconds, dt / rig.start_seconds),
        };
    }

    pub fn stop(&mut self) {
        self.current.weight = 0.;
        self.previous = self.current;
    }

    fn gait(&self, blend: f32) -> Gait {
        Gait {
            phase: self.previous.phase.lerp(self.current.phase, blend),
            weight: self.previous.weight.lerp(self.current.weight, blend),
            breath: self.previous.breath.lerp(self.current.breath, blend),
        }
    }
}

impl Joe {
    pub fn validate(&self, canvas: &Canvas) -> Result<()> {
        let positive = |n: f32| n > 0. && n.is_finite();
        let anchor = |p: Vec2| p.is_finite() && p.abs().max_element() <= 1.;
        ensure!(
            [
                self.size,
                self.head_size,
                self.torso_size,
                self.boot_size,
                self.arm_size,
                self.step_reach
            ]
            .into_iter()
            .all(|v| positive(v.x) && positive(v.y))
                && [
                    self.stride,
                    self.start_seconds,
                    self.stop_seconds,
                    self.step_lift,
                    self.leg_width,
                    self.ankle_lift,
                    self.bob,
                    self.sway,
                    self.breath_seconds,
                    self.breath_lift,
                    self.carry_size
                ]
                .into_iter()
                .all(positive)
                && self.stance > 0.
                && self.stance < 1.
                && self.arm_swing > 0.
                && self.arm_swing <= 1.
                && (0. ..FRAC_PI_4 * 0.5).contains(&self.turn_margin)
                && [self.head_at, self.torso_at, self.hip_at, self.carry_offset]
                    .into_iter()
                    .all(anchor),
            "Maße oder Laufzyklus von Joe"
        );
        for view in &self.views {
            ensure!(
                view.feet.into_iter().chain(view.shoulders).all(anchor),
                "Gelenkpunkte für {}",
                view.torso
            );
        }
        for id in self
            .views
            .iter()
            .flat_map(|v| [&v.head, &v.torso])
            .chain([&self.arm, &self.boot, &self.leg])
        {
            ensure!(canvas.has(id), "Grafik {id} fehlt in art.json");
        }
        Ok(())
    }

    // The foot travels backward at a constant rate while planted, then lifts and swings forward.
    fn foot(&self, phase: f32) -> (f32, f32) {
        if phase < self.stance {
            return (1. - 2. * phase / self.stance, 0.);
        }
        let swing = (phase - self.stance) / (1. - self.stance);
        let reach = swing * swing * (3. - 2. * swing);
        (2. * reach - 1., (PI * swing).sin())
    }

    pub fn paint(
        &self,
        c: &mut Canvas,
        camera: Camera,
        at: Vec2,
        animation: &JoeAnimation,
        blend: f32,
        item: Option<&str>,
    ) {
        let view_index = animation.facing.min(8 - animation.facing);
        let view = &self.views[view_index];
        let forward = Vec2::from_angle(FRAC_PI_4 * (2. - view_index as f32));
        let flip = if animation.facing > 4 { -1. } else { 1. };
        let scale = self.size * camera.unit;
        let root = camera.to_screen(at);
        let mirror = vec2(flip, 1.);
        let gait = animation.gait(blend);
        let phase = gait.phase * TAU;
        let rise = (1. - (2. * phase).cos()) * 0.5 * self.bob * gait.weight;
        let breath = (1. - (TAU * gait.breath).cos()) * 0.5 * self.breath_lift * (1. - gait.weight);
        let body = vec2(
            forward.y * phase.cos() * self.sway * gait.weight,
            -rise - breath,
        );
        let part = |c: &mut Canvas, id: &str, offset: Vec2, size: Vec2, angle: f32| {
            c.paint(
                id,
                root + offset * scale * mirror,
                size * scale * mirror,
                angle * flip,
                WHITE,
            );
        };
        let arm = |c: &mut Canvas, i: usize, stride: f32, item: Option<&str>| {
            let swing = stride * gait.weight * self.arm_swing;
            let (angle, length) = if item.is_some() {
                (
                    -forward.x * self.arm_swing,
                    1. - self.arm_swing * (1. + forward.y) * 0.4,
                )
            } else {
                (forward.x * swing, 1. - forward.y * swing)
            };
            let size = self.arm_size * vec2(1., length);
            let shoulder = view.shoulders[i] + body;
            let down = Vec2::from_angle(angle).perp() * size.y;
            part(c, &self.arm, shoulder + down * 0.40, size, angle);
            if let Some(id) = item {
                let center = shoulder + down * 0.79 + self.carry_offset;
                let size = scale.x * self.carry_size;
                c.sprite(id, root + center * scale * mirror, Vec2::splat(size));
            }
        };

        let steps = [gait.phase.fract(), (gait.phase + 0.5).fract()].map(|p| self.foot(p));
        arm(c, 0, steps[0].0, None);
        for (foot, (reach, lift)) in view.feet.into_iter().zip(steps) {
            let offset = forward * self.step_reach * reach - Vec2::Y * self.step_lift * lift;
            let boot = foot + offset * gait.weight;
            let hip = vec2(foot.x * self.hip_at.x, self.hip_at.y) + body;
            let ankle = boot - Vec2::Y * self.ankle_lift;
            let leg = (ankle - hip) * scale;
            part(
                c,
                &self.leg,
                hip.midpoint(ankle),
                vec2(self.leg_width, leg.length() / scale.y),
                leg.to_angle() - FRAC_PI_2,
            );
            part(
                c,
                &self.boot,
                boot,
                self.boot_size,
                -forward.x * self.arm_swing,
            );
        }
        part(c, &view.torso, self.torso_at + body, self.torso_size, 0.);
        arm(c, 1, steps[1].0, item);
        part(c, &view.head, self.head_at + body, self.head_size, 0.);
    }
}
