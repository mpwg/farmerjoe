//! Individual curves drive joint translations and rotations. Resolve names when
//! loading the model so that sampling a pose needs no allocations or lookups.

use anyhow::{Context, Result, ensure};
use glam::{Mat3, Vec3};
use serde::Deserialize;
use std::{collections::BTreeMap, f32::consts::TAU};

const MAX_TRACKS: usize = 32;
const MAX_JOINTS: usize = 32;
type Samples = [f32; MAX_TRACKS];

#[derive(Deserialize)]
#[serde(tag = "curve", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Track {
    Sine {
        rate: f32,
        #[serde(default)]
        phase: f32,
        #[serde(default)]
        absolute: bool,
    },
    Spin {
        rate: f32,
    },
    Step {
        rate: f32,
        #[serde(default)]
        absolute: bool,
    },
    Lift {
        rate: f32,
        side: f32,
    },
    Bounce {
        rate: f32,
        center: f32,
        amount: f32,
        idle_rate: f32,
        idle_amount: f32,
    },
    Peck {
        rate: f32,
        period: f32,
        duration: f32,
        power: u8,
    },
}

impl Track {
    fn valid(&self) -> bool {
        match *self {
            Self::Sine { rate, phase, .. } => rate.is_finite() && phase.is_finite(),
            Self::Spin { rate } | Self::Step { rate, .. } => rate.is_finite(),
            Self::Lift { rate, side } => rate.is_finite() && side.abs() == 1.,
            Self::Bounce {
                rate,
                center,
                amount,
                idle_rate,
                idle_amount,
            } => [rate, center, amount, idle_rate, idle_amount]
                .into_iter()
                .all(f32::is_finite),
            Self::Peck {
                rate,
                period,
                duration,
                power,
            } => {
                [rate, period, duration].into_iter().all(f32::is_finite)
                    && duration > 0.
                    && duration <= period
                    && power > 0
            }
        }
    }

    fn sample(&self, t: f32, walk: f32, style: f32, x: f32) -> f32 {
        match *self {
            Self::Sine {
                rate,
                phase,
                absolute,
            } => {
                let v = (t * rate + phase).sin();
                if absolute { v.abs() } else { v }
            }
            Self::Spin { rate } => t * rate,
            Self::Step { rate, absolute } => {
                let v = (t * rate).sin() * walk;
                if absolute { v.abs() } else { v }
            }
            Self::Lift { rate, side } => (side * (t * rate).cos()).max(0.) * walk,
            Self::Bounce {
                rate,
                center,
                amount,
                idle_rate,
                idle_amount,
            } => {
                ((t * rate).cos().abs() - center) * walk * amount
                    + (t * idle_rate + style).sin() * idle_amount
            }
            Self::Peck {
                rate,
                period,
                duration,
                power,
            } => {
                let phase = (t * rate + x).rem_euclid(period);
                if phase < duration {
                    (phase / duration * TAU).sin().powi(power.into())
                } else {
                    0.
                }
            }
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Blink<T> {
    Periodic {
        period: f32,
        after: f32,
        #[serde(default)]
        phase: f32,
        #[serde(default)]
        variant_delay: f32,
    },
    Track {
        track: T,
        after: f32,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Angle<T> {
    track: T,
    gain: f32,
    rest: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct JointSpec {
    #[serde(default)]
    origin: Vec3,
    #[serde(default)]
    shift: BTreeMap<String, Vec3>,
    pitch: Option<Angle<String>>,
    roll: Option<Angle<String>>,
}

struct Joint {
    origin: Vec3,
    shift: Vec<(usize, Vec3)>,
    pitch: Option<Angle<usize>>,
    roll: Option<Angle<usize>>,
}

pub(super) struct Rig {
    tracks: Vec<Track>,
    joints: Vec<Joint>,
    blink: Option<Blink<usize>>,
}

#[derive(Clone, Copy, Default)]
struct Frame {
    origin: Vec3,
    basis: Mat3,
    roll: f32,
}

pub(super) struct Pose {
    frames: [Frame; MAX_JOINTS + 1],
    pub(super) blink: bool,
}

impl Pose {
    pub(super) fn point(&self, joint: usize, p: Vec3) -> Vec3 {
        let frame = &self.frames[joint];
        frame.origin + frame.basis * p
    }
    pub(super) fn roll(&self, joint: usize) -> f32 {
        self.frames[joint].roll
    }
}

impl Rig {
    pub(super) fn compile(
        tracks: BTreeMap<String, Track>,
        specs: BTreeMap<String, JointSpec>,
        blink: Option<Blink<String>>,
    ) -> Result<Self> {
        ensure!(
            tracks.len() <= MAX_TRACKS && specs.len() <= MAX_JOINTS,
            "Zu viele Animationsspuren oder Gelenke"
        );
        for (name, track) in &tracks {
            ensure!(
                !name.is_empty() && track.valid(),
                "Ungültige Animationsspur {name}"
            );
        }
        let index = |name: &str| {
            tracks
                .keys()
                .position(|k| k == name)
                .with_context(|| format!("Unbekannte Animationsspur {name}"))
        };
        let angle = |a: Angle<String>| -> Result<_> {
            ensure!(
                a.gain.is_finite() && a.rest.is_finite(),
                "Ungültiger Winkel"
            );
            Ok(Angle {
                track: index(&a.track)?,
                gain: a.gain,
                rest: a.rest,
            })
        };
        let mut joints = Vec::new();
        for (id, spec) in specs {
            ensure!(
                !id.is_empty() && spec.origin.is_finite(),
                "Ungültiger Gelenkanker {id}"
            );
            let mut shift = Vec::new();
            for (name, delta) in spec.shift {
                ensure!(
                    delta.is_finite(),
                    "Gelenk {id}, ungültige Verschiebung {name}"
                );
                shift.push((index(&name).with_context(|| format!("Gelenk {id}"))?, delta));
            }
            joints.push(Joint {
                origin: spec.origin,
                shift,
                pitch: spec
                    .pitch
                    .map(angle)
                    .transpose()
                    .with_context(|| format!("Gelenk {id}"))?,
                roll: spec
                    .roll
                    .map(angle)
                    .transpose()
                    .with_context(|| format!("Gelenk {id}"))?,
            });
        }
        let blink = match blink {
            Some(Blink::Periodic {
                period,
                after,
                phase,
                variant_delay,
            }) => {
                ensure!(
                    [period, after, phase, variant_delay]
                        .into_iter()
                        .all(f32::is_finite)
                        && (0. ..period).contains(&after),
                    "Ungültiger Blinzelzyklus"
                );
                Some(Blink::Periodic {
                    period,
                    after,
                    phase,
                    variant_delay,
                })
            }
            Some(Blink::Track { track, after }) => {
                ensure!(after.is_finite(), "Ungültige Blinzelschwelle");
                Some(Blink::Track {
                    track: index(&track)?,
                    after,
                })
            }
            None => None,
        };
        Ok(Self {
            tracks: tracks.into_values().collect(),
            joints,
            blink,
        })
    }

    pub(super) fn sample(&self, origin: Vec3, yaw: f32, walk: f32, t: f32, style: f32) -> Pose {
        let mut samples = Samples::default();
        for (value, track) in samples.iter_mut().zip(&self.tracks) {
            *value = track.sample(t, walk, style, origin.x);
        }
        let blink = match self.blink {
            Some(Blink::Periodic {
                period,
                after,
                phase,
                variant_delay,
            }) => (t + phase + style * variant_delay).rem_euclid(period) > after,
            Some(Blink::Track { track, after }) => samples[track] > after,
            None => false,
        };
        let mut frames = [Frame::default(); MAX_JOINTS + 1];
        // Slot zero maps model-local coordinates straight into world space.
        let root = Mat3::from_rotation_y(yaw);
        frames[0] = Frame {
            origin,
            basis: root,
            roll: 0.,
        };
        for (frame, joint) in frames[1..].iter_mut().zip(&self.joints) {
            let mut offset = joint.origin;
            for &(track, delta) in &joint.shift {
                offset += delta * samples[track];
            }
            frame.origin = origin + root * offset;
            frame.basis = root;
            if let Some(angle) = &joint.pitch {
                frame.basis *=
                    Mat3::from_rotation_x(angle.rest + angle.gain * samples[angle.track]);
            }
            if let Some(angle) = &joint.roll {
                frame.roll = angle.rest + angle.gain * samples[angle.track];
                frame.basis *= Mat3::from_rotation_z(frame.roll);
            }
        }
        Pose { frames, blink }
    }
}
