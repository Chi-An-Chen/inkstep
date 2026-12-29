// SPDX-License-Identifier: LicenseRef-Inkstep-Artwork
// Copyright (c) 2026 Chi-An-Chen. All rights reserved. See ARTWORK.md.
//! Inkstep's articulated rig. X is the kitten's left, Y is up, Z is forward.
//! Distances are world units, angles in radians, clip phase normalized to [0,1).
#[path = "icon.rs"]
pub mod icon;
use crate::render::*;
use inkstep_core::art::Clip::{self, *};
use std::f32::consts::{PI, TAU};
const COAT: Mat = soft(V(9., 9., 11.));
const FACE: Mat = soft(V(11., 11., 13.));
const PAWS: Mat = soft(V(11., 11., 14.));
const DARK: Mat = soft(V(6., 6., 8.));
const GOLD: Mat = flat(V(255., 237., 195.));
const INK: Mat = flat(V(9., 9., 11.));
const LIGHT: Mat = flat(V(255., 231., 160.));
fn ease(x: f32) -> f32 {
    let k = x.clamp(0., 1.);
    k * k * (3. - 2. * k)
}
fn step(t: f32, a: f32, b: f32) -> f32 {
    ease((t - a) / (b - a))
}
fn pulse(t: f32, a: f32, peak: f32, b: f32) -> f32 {
    step(t, a, peak) * step(t, b, peak)
}
fn ball(c: &mut Studio, f: Frame, p: V, r: f32, m: Mat) {
    c.oval(f.at(p), V(r, r, r), m)
}
fn sparkle(c: &mut Studio, p: V, s: f32, angle: f32) {
    if s < 0.01 {
        return;
    }
    let f = Frame::root().at(p).rz(angle);
    for j in 0..2 {
        c.oval(
            f.rz(j as f32 * PI / 2.),
            V(0.035 * s, 0.126 * s, 0.028 * s),
            flat(V(255., 182., 41.)),
        )
    }
    ball(c, f, V(0., 0., 0.025 * s), 0.039 * s, LIGHT)
}
#[derive(Default)]
struct Expression {
    blink: f32,
    // One lid opens independently while the kitten stays curled up.
    peek: f32,
    look: V,
    happy: bool,
    twitch: f32,
    ears: f32,
    yawn: f32,
}

// Ears and the tilt of the head carry the expression even on a 1x display.
fn head(c: &mut Studio, h: Frame, face: Expression) {
    c.oval(h, V(0.725, 0.627, 0.566), FACE);
    for s in [-1., 1.] {
        let e = h
            .at(V(s * 0.394, 0.168, -0.03))
            .rz(-s * (0.368 + face.ears + if s > 0. { face.twitch } else { 0. }));
        for j in 0..=56 {
            let t = j as f32 / 56.;
            let w = 0.305 - 0.235 * t;
            c.oval(
                e.at(V(-s * 0.043 * t * t, t * 0.708, -0.037 * t)),
                V(w, 0.067, w * 0.76),
                FACE,
            )
        }
        let eye = h.at(V(s * 0.277, -0.079, 0.524)).ry(s * 0.358).rx(0.145);
        let blink = face.blink - if s > 0. { face.peek } else { 0. };
        if blink > 0.72 {
            let d = if face.happy { 1. } else { -1. };
            c.tube(
                eye,
                [
                    V(-0.117, 0., 0.014),
                    V(-0.062, 0.077 * d, 0.027),
                    V(0.062, 0.077 * d, 0.027),
                    V(0.117, 0., 0.014),
                ],
                [0.013, 0.024, 0.024, 0.013],
                1.,
                GOLD,
            );
        } else {
            let a = (1. - blink * 0.96).max(0.2);
            c.oval(eye, V(0.155, 0.158 * a, 0.037), GOLD);
            c.oval(
                eye.at(V(
                    0.03 * face.look.0 + 0.023,
                    0.024 * face.look.1 * a + 0.019,
                    0.012,
                )),
                V(0.101, 0.11 * a, 0.032),
                INK,
            );
        }
    }
    if face.yawn > 0.04 {
        // The mouth only appears for the yawn. Keep the same warm pink as the pads.
        let jaw = h.at(V(0., -0.264, 0.531)).rx(0.398);
        let k = face.yawn;
        c.oval(
            jaw,
            V(0.104 * k.sqrt(), 0.151 * k, 0.031),
            flat(V(122., 62., 64.)),
        );
        c.oval(
            jaw.at(V(0., -0.076 * k, 0.026)),
            V(0.079 * k.sqrt(), 0.060 * k, 0.016),
            flat(V(215., 135., 122.)),
        );
    }
}
fn toe(c: &mut Studio, f: Frame, pads: bool) {
    c.oval(f, V(0.133, 0.129, 0.158), PAWS);
    if pads {
        c.oval(
            f.at(V(0., -0.024, 0.148)),
            V(0.057, 0.044, 0.017),
            flat(V(184., 105., 101.)),
        );
        for i in -1..=1 {
            let u = i as f32;
            ball(
                c,
                f,
                V(
                    u * 0.059,
                    0.05 + 0.024 * (1. - u.abs()),
                    0.135 - 0.021 * u.abs(),
                ),
                0.023,
                flat(V(215., 135., 122.)),
            )
        }
    }
}
fn standing_tail(az: f32, wave: f32) -> [V; 4] {
    let side = az.cos().powi(6);
    let tip = V(
        0.44 + wave * 0.264,
        0.975 + 0.144 * wave,
        -1.142 + 0.053 * wave,
    ) + V((0.595 - 0.225 * wave) * side, -0.351 * side, 0.273 * side);
    [
        V(0., 0.09, -0.57),
        V(0.112 + 1.056 * side, 0.07, -1.205 + 0.269 * side),
        V(
            0.066 + 0.335 * wave + side * 1.052,
            tip.1 + 0.19,
            tip.2 - 0.248,
        ),
        tip,
    ]
}

// At the left display edge the kitten peeks right, paws curled over the edge.
// Mirroring the complete sprite also mirrors its gaze. No ground plane here.
fn edge_peek(mut c: Studio, side: usize, u: f32) -> Vec<u8> {
    let lean = step(u, 0., 0.36) * (1. - step(u, 0.73, 1.));
    let tip = pulse(u, 0.26, 0.50, 0.88);
    let h = Frame::root()
        .at(V(-2.04 + 0.61 * lean, -0.04 + 0.074 * tip, 0.))
        .rz(-0.31 + 0.13 * tip)
        .ry(0.28 + 0.13 * tip);
    head(
        &mut c,
        h,
        Expression {
            blink: pulse(u, 0.50, 0.58, 0.68),
            look: V(1., -0.23, 0.),
            twitch: pulse(u, 0.18, 0.3, 0.42) * 0.22,
            happy: true,
            ..Expression::default()
        },
    );
    for s in [-1., 1.] {
        let lift = if s > 0. {
            step(u, 0.22, 0.40) * (1. - step(u, 0.63, 0.82))
        } else {
            lean
        };
        let foot = Frame::root()
            .at(V(-1.99 + 0.29 * lift, s * 0.61, 0.76))
            .rz(-1.4);
        toe(&mut c, foot, false);
    }
    let mut pixels = c.finish(0.031);
    // Reserve one texel on the clipped edge for the atlas sampler.
    for row in pixels.chunks_exact_mut(4 * side) {
        row[..4].fill(0);
    }
    pixels
}

pub fn render(clip: Clip, dir: u32, t: f32, side: usize, aa: usize) -> Vec<u8> {
    let mut c = Studio::new(side, aa);
    // Loops sample [0, 1). A gesture must also land exactly on its final pose
    // so it can join the resting frame, hold there or run in reverse.
    let n = clip.frames() as f32;
    let u = (t * n / (n - 1.)).min(1.);
    if clip == EdgePeek {
        return edge_peek(c, side, u);
    }
    let phase = if matches!(
        clip,
        Settle | Drowse | Pet | Knead | Loaf | Yawn | ShakePaw | ChaseTail
    ) {
        if u == 1. {
            0.
        } else {
            u * TAU
        }
    } else {
        t * TAU
    };
    let walk = clip == Walk;
    let run = clip == Run;
    let sit = matches!(
        clip,
        Sit | Paw
            | OtherPaw
            | Wash
            | Peek
            | Dizzy
            | CurlUp
            | Pet
            | Knead
            | Loaf
            | Yawn
            | ShakePaw
            | ChaseTail
    );
    let sleep = matches!(clip, Sleep | Drowse);
    let settling = clip == Settle;
    let seated = if settling {
        step(u, 0.35, 0.96)
    } else if sit {
        1.
    } else {
        0.
    };
    let pet = if clip == Pet {
        pulse(u, 0., 0.5, 1.)
    } else {
        0.
    };
    let rouse = if clip == Drowse {
        pulse(u, 0.04, 0.42, 1.)
    } else {
        0.
    };
    let loaf = if clip == Loaf { step(u, 0.04, 0.7) } else { 0. };
    let yawn = if clip == Yawn {
        pulse(u, 0.06, 0.51, 0.94)
    } else {
        0.
    };
    let knead = if clip == Knead {
        step(u, 0., 0.14) * (1. - step(u, 0.86, 1.))
    } else {
        0.
    };
    let press = knead * (2. * phase).sin();
    let flick = if clip == ShakePaw {
        step(u, 0., 0.29) * (1. - step(u, 0.71, 1.))
    } else {
        0.
    };
    let shake = flick * (phase * 3.8).sin();
    let chase = if clip == ChaseTail {
        step(u, 0., 0.22) * (1. - step(u, 0.75, 1.))
    } else {
        0.
    };
    let crouch = if clip == Hunt {
        step(u, 0., 0.25) * (1. - step(u, 0.54, 0.68))
    } else {
        0.
    };
    let wiggle = crouch * (u * TAU * 3.9).sin();
    let feint = if clip == Hunt {
        pulse(u, 0.52, 0.73, 1.)
    } else {
        0.
    };
    // The head settles after the haunches. The tail wraps last.
    let curl_down = clip == CurlUp;
    let down = if sleep {
        1.
    } else if curl_down {
        step(t, 0., 0.72)
    } else {
        0.
    };
    let lower = if sleep {
        1.
    } else if curl_down {
        step(t, 0.11, 0.90)
    } else {
        0.
    };
    let tuck = if sleep {
        1.
    } else if curl_down {
        step(t, 0.24, 0.95)
    } else {
        0.
    };
    let roll = clip == Roll;
    let stretch = if clip == Stretch {
        pulse(t, 0., 0.46, 1.).powf(0.5)
    } else {
        0.
    };
    let jumping = clip == Pounce;
    let paw_side = if clip == OtherPaw { 1. } else { -1. };
    let paw = if matches!(clip, Paw | OtherPaw) {
        pulse(t, 0., 0.32, 1.)
    } else {
        0.
    };
    let hop = if jumping {
        pulse(t, 0.19, 0.51, 0.83)
    } else {
        0.
    };
    let duck = if jumping {
        pulse(t, 0., 0.14, 0.3) * 0.17 + pulse(t, 0.72, 0.86, 1.) * 0.16
    } else {
        0.
    };
    let brake = if clip == Brake {
        pulse(t, 0., 0.36, 1.)
    } else {
        0.
    };
    let wash = if clip == Wash {
        pulse(t, 0., 0.38, 1.).min(0.6) / 0.6
    } else {
        0.
    };
    let lean = if clip == Peek {
        pulse(t, 0., 0.45, 1.)
    } else {
        0.
    };
    let heading = dir as f32 * TAU / 16.;
    let az = if settling {
        heading * (1. - step(u, 0.04, 0.83))
    } else {
        heading
    };
    let breath = if clip == Loaf {
        phase.sin() * 0.025 * (1. - loaf)
    } else if sit || sleep {
        phase.sin() * 0.025
    } else {
        0.
    };
    let bounce = if walk {
        phase.sin().abs() * 0.065
    } else if run {
        0.1 - 0.115 * phase.cos()
    } else {
        0.
    };
    let face_shift = if sit {
        0.06 * phase.sin() * (1. - loaf)
    } else {
        0.
    };
    let base = Frame::root().rx(0.328).at(V(0., -1.044, 0.));
    let turn = if roll { TAU * step(t, 0.06, 0.91) } else { 0. };
    let spin = if clip == ChaseTail {
        // Pivot around the hindquarters rather than tumbling like a roll.
        TAU * step(u, 0.17, 0.89)
    } else if clip == Dizzy {
        TAU * step(t, 0., 0.67)
    } else {
        0.
    };
    let curl = if roll {
        pulse(t, 0., 0.38, 1.).min(0.53) / 0.53
    } else {
        0.
    };
    let pose = base
        .at(V(0., hop * 0.37 + curl * 0.09, 0.))
        .at(V(0., 0., -0.20 * chase + 0.32 * feint))
        .ry(az + spin + wiggle * 0.095 + 1.04 * loaf)
        .at(V(0., 0., 0.20 * chase))
        .at(V(0., 0.93, 0.))
        .rz(turn)
        .at(V(0., -0.93, 0.));
    {
        let sc = 1. - hop * 0.4;
        let shadow_angle = if clip == ChaseTail {
            spin
        } else {
            az + 1.04 * loaf
        };
        c.shadow(
            base.apply(V(0., 0.005, 0.28 * feint)),
            (0.94 + 0.21 * shadow_angle.sin().abs()) * sc,
            (0.43 + shadow_angle.cos().abs() * 0.134) * sc,
            0.185 * sc,
        );
    }
    let sway = if walk { 0.055 * phase.cos() } else { 0. };
    let upright = V(
        sway - wiggle * 0.086,
        0.658 + bounce - duck - 0.071 * brake - 0.079 * crouch - 0.082 * feint,
        -0.096 + curl * 0.126 - 0.14 * crouch,
    );
    let haunches = V(
        0.069 * pet - 0.074 * press + 0.064 * flick,
        0.633 + breath - 0.166 * loaf - 0.044 * knead + 0.056 * yawn,
        -0.18 + 0.086 * knead - 0.10 * loaf,
    );
    let body_pos = mix(
        mix(upright, haunches, seated),
        V(0.21, 0.369 + breath, -0.09),
        down,
    );
    let pitch = 0.28 * stretch - 0.11 * brake
        + 0.46 * crouch
        + 0.31 * feint
        + if run { 0.14 * phase.sin() } else { 0. };
    let body = pose
        .at(body_pos)
        .rx(pitch - 0.44 * seated * (1. - down) * (1. - loaf));
    if sleep || curl_down {
        c.oval(
            body,
            mix(
                V(0.421, 0.433, 0.737),
                V(0.851, 0.425 + breath, 0.562),
                down,
            ),
            COAT,
        )
    } else {
        c.oval(
            body,
            V(
                0.421 + 0.135 * loaf,
                0.433 + 0.143 * curl + 0.06 * loaf,
                0.737 - 0.115 * curl + 0.155 * loaf,
            ),
            COAT,
        )
    }
    // Tail bends from its base; the tip trails behind the stride.
    let tail = if walk || run || sleep || sit {
        (phase - 0.62).sin()
    } else {
        0.
    };
    if sit || sleep || settling {
        let wave = if settling {
            -0.62_f32.sin()
        } else {
            tail * (1. - loaf)
        };
        let mut path = [
            V(0.205, 0.422, -0.417),
            V(0.55 + 0.49 * chase, 0.112 + 0.14 * chase, -0.66),
            V(
                1.31 + 0.25 * chase,
                0.05 + 1.43 * chase,
                -0.13 + 0.17 * chase,
            ),
            V(
                0.954 + wave * 0.113 + 0.13 * chase,
                0.195 + wave * 0.043 + 0.17 * pet + (0.85 + 0.26 * (phase * 3.).sin()) * chase,
                0.453 + (0.16 + 0.18 * (phase * 3.).cos()) * chase,
            ),
        ];
        if clip == Loaf {
            // Fold the tip round the near flank, just under the chin.
            let wrapped = [
                V(0.0, 0.49, -0.94),
                V(-0.64, 0.15, -1.34),
                V(-0.79, 0.09, -0.08),
                V(-0.38, 0.16, 0.53),
            ];
            for (point, dst) in path.iter_mut().zip(wrapped) {
                *point = mix(*point, dst, loaf);
            }
        }
        if clip == ChaseTail {
            // As the muzzle nearly catches it, flick the tip under the chin.
            let duck = pulse(u, 0.56, 0.71, 0.9);
            path[2].1 -= 0.51 * duck;
            path[3].1 -= 0.55 * duck;
            path[3].2 += 0.126 * duck;
        }
        let curled = [
            V(0.842, 0.422, 0.),
            V(1.39, 0.19, 0.59),
            V(0.671, 0.106, 0.936),
            V(0.196, 0.151 + tail * 0.029, 0.95),
        ];
        let mut a = [0.109, 0.113, 0.087, 0.065];
        if settling {
            // The tail follows the turn a little later than the haunches.
            let drop = step(u, 0.42, 1.);
            let raised = standing_tail(az, 0.);
            let root = body_pos;
            for i in 0..4 {
                path[i] = mix(raised[i] + root, path[i], drop);
                a[i] = [0.105, 0.087, 0.072, 0.054][i] * (1. - drop) + a[i] * drop;
            }
        }
        let b = [0.14, 0.13, 0.135, 0.105];
        c.tube(
            pose,
            std::array::from_fn(|i| mix(path[i], curled[i], tuck)),
            std::array::from_fn(|i| a[i] + tuck * (b[i] - a[i])),
            1.,
            COAT,
        )
    } else {
        let tail_frame = body.scale(1. - 0.52 * curl);
        let mut path = standing_tail(az, tail);
        if run {
            let tip = V(0.11 + 0.15 * tail, 0.42 + 0.19 * tail, -1.408);
            path[1] = V(0.112, 0.07, -1.205);
            path[2] = V(0.066 + 0.335 * tail, tip.1 + 0.19, tip.2 - 0.248);
            path[3] = tip;
        }
        if clip == Hunt {
            path[1] = mix(path[1], V(0.84, -0.78, -0.86), crouch);
            path[2] = mix(path[2], V(1.42, -0.66, -0.84), crouch);
            path[3] = mix(
                path[3],
                V(1.20 + 0.13 * wiggle, 0.062 + 0.12 * wiggle, -0.88),
                crouch,
            );
        }
        c.tube(tail_frame, path, [0.105, 0.087, 0.072, 0.054], 1., COAT)
    }
    let dizzy = if clip == Dizzy {
        pulse(t, 0.52, 0.65, 1.)
    } else {
        0.
    };
    let headpos = if sleep || curl_down {
        mix(
            V(0., 1.256 + breath, 0.239),
            V(
                -0.347 + 0.064 * rouse,
                0.471 + breath + 0.156 * rouse,
                0.317,
            ),
            lower,
        )
    } else if sit || settling {
        V(
            0.095 * lean - 0.095 * wash + 0.257 * pet - 0.090 * press
                + 0.103 * flick
                + 0.253 * chase,
            1.256 + breath - paw * 0.056 - 0.133 * wash - dizzy * 0.219 + 0.079 * pet
                - 0.34 * loaf
                - 0.119 * knead
                - 0.046 * press.abs()
                + 0.118 * yawn
                - 0.15 * chase
                - 0.032 * (1. - seated),
            0.239 + wash * 0.095 + 0.13 * knead + 0.23 * loaf + 0.221 * (1. - seated),
        )
    } else {
        V(
            sway * 0.5 - 0.074 * wiggle,
            1.224 + bounce * 0.757
                - 0.75 * stretch
                - 0.281 * curl
                - duck
                - 0.109 * brake
                - 0.565 * crouch
                - 0.341 * feint
                - 0.075 * hop,
            0.46 + 0.183 * stretch - 0.215 * curl - 0.069 * brake + 0.106 * crouch + 0.12 * feint,
        )
    };
    let tilt = if sleep || curl_down {
        0.112 * lower - 0.191 * rouse
    } else {
        0.32 * lean + paw_side * 0.164 * paw + 0.14 * wash + 0.309 * dizzy + 0.315 * pet
            - 0.077 * press
            - 0.13 * flick
            + 0.157 * chase
            + if clip == Sit { 0.057 * phase.sin() } else { 0. }
    };
    let nod = if sleep || curl_down {
        -0.144 + 0.231 * lower - 0.153 * rouse
    } else {
        -0.144 + 0.18 * stretch + 0.222 * wash + 0.18 * dizzy - 0.343 * yawn - 0.161 * pet
            + 0.157 * knead
            + 0.116 * loaf
            + 0.137 * flick
            + 0.162 * chase
            - 0.143 * crouch
            + if run { 0.067 * phase.sin() } else { 0. }
    };
    // The gaze leads the body, with a neck limit even on a full 180° turn.
    let lead = if settling {
        (heading * (1. - step(u, 0., 0.55)) - az).max(-1.02)
    } else {
        0.
    };
    let headframe = pose
        .at(headpos)
        .ry(
            face_shift - 0.29 * wash + 0.146 * lean - 0.17 * az.sin() + lead + 0.271 * pet
                - 0.207 * flick
                - 0.83 * loaf
                + 0.203 * rouse
                + 1.24 * chase
                - 0.147 * wiggle,
        )
        .rx(nod)
        .rz(tilt);
    let blink = match clip {
        Sleep | Drowse => 1.,
        CurlUp => step(t, 0.32, 0.73),
        Stand => t * 1.25,
        Sit => pulse(t, 0.36, 0.43, 0.51),
        Wash => wash,
        Stretch => stretch,
        Roll => curl,
        Peek => pulse(t, 0.56, 0.644, 0.71),
        Dizzy => dizzy,
        Pet => step(u, 0.075, 0.27) * (1. - step(u, 0.73, 0.94)),
        Knead => 0.62 * knead + 0.38 * pulse(u, 0.27, 0.45, 0.69),
        Loaf => step(u, 0.33, 0.7),
        Yawn => step(u, 0.04, 0.31) * (1. - step(u, 0.69, 0.96)),
        ShakePaw => pulse(u, 0.39, 0.51, 0.65),
        Settle => pulse(u, 0.61, 0.77, 0.93),
        _ => 0.,
    };
    head(
        &mut c,
        headframe,
        Expression {
            blink,
            peek: 0.72 * rouse,
            look: V(
                lean - flick + chase + rouse,
                0.32 * lean - flick - knead + crouch,
                0.,
            ),
            happy: !sleep && !curl_down && !matches!(clip, Stand | Loaf),
            twitch: match clip {
                Sit => pulse(t, 0.13, 0.20, 0.28) * 0.205,
                Drowse => pulse(u, 0., 0.14, 0.39) * 0.334,
                _ => 0.,
            },
            ears: 0.417 * pet + 0.16 * yawn + 0.14 * crouch,
            yawn: pulse(u, 0.19, 0.5, 0.84) * yawn.sqrt(),
        },
    );
    if !sleep && lower < 0.98 {
        for s in [-1., 1.] {
            for front in [false, true] {
                let z = if front { 1. } else { -1. };
                let swing = if run {
                    phase + if front { 0. } else { 2.39 } + s * 0.36
                } else {
                    phase + if s * z < 0. { PI } else { 0. }
                };
                let forward = if run {
                    swing.cos() * 0.322
                } else if walk {
                    swing.cos() * 0.239
                } else {
                    0.
                };
                let up = if walk {
                    0.196 * swing.sin().max(0.)
                } else if run {
                    0.226 * swing.sin().max(0.) + bounce * 0.692
                } else {
                    0.
                };
                let anchor = body.apply(V(s * 0.244, -0.065, z * 0.377));
                let mut toe_pos = V(
                    s * 0.244,
                    0.136 + up + curl * 0.413,
                    z * (0.425 - 0.18 * curl) + forward,
                );
                if seated > 0. {
                    let tucked = if front {
                        V(s * 0.216, 0.151, 0.472)
                    } else {
                        V(s * 0.339, 0.165, 0.064)
                    };
                    toe_pos = mix(toe_pos, tucked, seated);
                    if !front {
                        c.oval(
                            pose.at(V(s * (0.36 - 0.18 * down), 0.344, -0.194))
                                .scale(seated),
                            V(0.251, 0.303, 0.368),
                            DARK,
                        );
                    }
                }
                if settling {
                    let at = if z * s < 0. { 0.26 } else { 0.54 };
                    toe_pos.1 +=
                        0.143 * pulse(u, at - 0.25, at, at + 0.25) * (heading * 0.85).min(1.);
                }
                if chase > 0. {
                    let pivot = 3. * phase + if z * s < 0. { PI } else { 0. };
                    toe_pos.0 += 0.088 * chase * pivot.cos();
                    toe_pos.1 += 0.166 * chase * pivot.sin().max(0.);
                    toe_pos.2 += 0.153 * chase * z;
                }
                if front {
                    toe_pos.2 += 0.547 * stretch + 0.19 * brake + 0.116 * yawn;
                    if clip == Knead {
                        // One forepaw holds the ground while the other lifts.
                        let lift = (s * press).max(0.);
                        toe_pos.0 += s * 0.105 * knead;
                        toe_pos.1 += 0.27 * lift;
                        toe_pos.2 += 0.468 * knead - 0.236 * lift;
                    }
                    if clip == ShakePaw && s < 0. {
                        toe_pos = mix(
                            toe_pos,
                            V(-0.768 - 0.159 * shake, 0.784 - 0.132 * shake, 0.877),
                            flick,
                        );
                    }
                    if clip == Hunt {
                        toe_pos.0 += s * (0.086 * crouch + 0.234 * feint);
                        toe_pos.1 += 0.212 * feint;
                        toe_pos.2 += 0.294 * crouch + (0.808 + s * 0.086) * feint;
                    }
                    if s == paw_side {
                        toe_pos = mix(toe_pos, V(s * 0.882, 1.267, 0.93), paw);
                    }
                    if s < 0. {
                        toe_pos = mix(
                            toe_pos,
                            V(-0.417, 0.836 + 0.106 * (phase * 3.).sin(), 0.946),
                            wash,
                        );
                    }
                    toe_pos = mix(toe_pos, V(s * 0.774, 1.04, 1.003), hop);
                }
                toe_pos = mix(toe_pos, V(s * 0.12, 0.27, 0.14), down.max(loaf));
                let reach = if front {
                    hop.max(if s == paw_side { paw } else { 0. })
                        .max(if s < 0. { flick } else { 0. })
                        .max(feint)
                } else {
                    0.
                };
                let wrist = if front && s < 0. { shake * 0.49 } else { 0. };
                let foot = pose.at(toe_pos).rz(wrist).scale(1. + reach * 0.247);
                let pads = reach > 0.56;
                let elbow = mix(anchor, foot.p, 0.53)
                    + pose.rot(V(s * 0.027, -0.046, if front { -0.043 } else { 0.083 }));
                let start = Frame::root().at(anchor);
                c.line(
                    start,
                    O,
                    elbow - anchor,
                    0.126,
                    if front { COAT } else { DARK },
                );
                c.line(
                    Frame::root(),
                    elbow,
                    foot.p,
                    0.12,
                    if front { COAT } else { DARK },
                );
                toe(&mut c, foot, pads);
                if up + hop + curl < 0.175 && turn < 0.01 && toe_pos.1 < 0.2 {
                    c.shadow(
                        pose.apply(V(toe_pos.0, 0.013, toe_pos.2)),
                        0.269,
                        0.092,
                        0.20,
                    );
                }
            }
        }
    }
    if clip == Dizzy && t > 0.55 {
        for i in 0..3 {
            let a = phase * 2.4 + TAU * (i as f32) / 3.;
            sparkle(
                &mut c,
                V(0.808 * a.cos(), 1.287 + a.sin() * 0.173, 1.655),
                dizzy,
                a,
            )
        }
    }
    c.finish(0.031)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(clip: Clip, dir: u32, index: u32) -> Vec<u8> {
        render(clip, dir, index as f32 / clip.frames() as f32, 96, 2)
    }

    fn same(actual: Vec<u8>, expected: &[u8], clip: Clip) {
        assert!(
            actual == expected,
            "{clip:?} does not match its resting pose"
        );
    }

    #[test]
    fn gestures_join_their_resting_poses() {
        let sitting = frame(Sit, 0, 0);
        for dir in 0..Settle.directions() {
            same(frame(Settle, dir, 0), &frame(Stand, dir, 0), Settle);
            same(frame(Settle, dir, Settle.frames() - 1), &sitting, Settle);
        }
        for (clip, from) in [
            (Drowse, Sleep),
            (Hunt, Stand),
            (Knead, Sit),
            (Yawn, Sit),
            (Pet, Sit),
            (ShakePaw, Sit),
            (ChaseTail, Sit),
        ] {
            let rest = frame(from, 0, 0);
            same(frame(clip, 0, 0), &rest, clip);
            same(frame(clip, 0, clip.frames() - 1), &rest, clip);
        }
        same(frame(Loaf, 0, 0), &sitting, Loaf);
        let held = frame(Loaf, 0, Loaf.frames() - 1);
        for index in Loaf.frames() * 7 / 10..Loaf.frames() - 1 {
            same(frame(Loaf, 0, index), &held, Loaf);
        }
    }
}
