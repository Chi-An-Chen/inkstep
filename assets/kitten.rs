// SPDX-License-Identifier: LicenseRef-Inkstep-Artwork
// Copyright (c) 2026 Chi-An-Chen. All rights reserved. See ARTWORK.md.
//! Inkstep's articulated rig. X is the kitten's left, Y is up, Z is forward.
//! Distances are world units, angles in radians, clip phase normalized to [0,1).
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
// Features are limited to two rings. Ears and the tilt of the head
// carry the expression even on a 1x display.
fn head(c: &mut Studio, h: Frame, blink: f32, look: V, happy: bool, twitch: f32) {
    c.oval(h, V(0.725, 0.627, 0.566), FACE);
    for s in [-1., 1.] {
        let e = h
            .at(V(s * 0.394, 0.168, -0.03))
            .rz(-s * (0.368 + if s > 0. { twitch } else { 0. }));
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
        if blink > 0.72 {
            let d = if happy { 1. } else { -1. };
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
                eye.at(V(0.03 * look.0 + 0.023, 0.024 * look.1 * a + 0.019, 0.012)),
                V(0.101, 0.11 * a, 0.032),
                INK,
            );
        }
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
pub fn render(clip: Clip, dir: u32, t: f32, side: usize, aa: usize, portrait: bool) -> Vec<u8> {
    let mut c = Studio::new(side, aa);
    let phase = t * TAU;
    let walk = clip == Walk;
    let run = clip == Run;
    let sit = matches!(clip, Sit | Paw | OtherPaw | Wash | Peek | Dizzy | CurlUp);
    let sleep = clip == Sleep;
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
    let az = dir as f32 * TAU / 16.;
    let breath = if sit || sleep {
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
    let face_shift = if sit { 0.06 * phase.sin() } else { 0. };
    let base = Frame::root().rx(0.328).at(V(0., -1.044, 0.));
    let turn = if roll { TAU * step(t, 0.06, 0.91) } else { 0. };
    let spin = if clip == Dizzy {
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
        .ry(az + spin)
        .at(V(0., 0.93, 0.))
        .rz(turn)
        .at(V(0., -0.93, 0.));
    if !portrait {
        let sc = 1. - hop * 0.4;
        c.shadow(
            base.apply(V(0., 0.005, 0.)),
            (0.94 + 0.21 * az.sin().abs()) * sc,
            (0.43 + az.cos().abs() * 0.134) * sc,
            0.185 * sc,
        );
    }
    let sway = if walk { 0.055 * phase.cos() } else { 0. };
    let body_pos = if sleep || sit {
        mix(
            V(0., 0.633 + breath, -0.18),
            V(0.21, 0.369 + breath, -0.09),
            down,
        )
    } else {
        V(
            sway,
            0.658 + bounce - duck - 0.071 * brake,
            -0.096 + curl * 0.126,
        )
    };
    let body = pose.at(body_pos).rx(if sit {
        -0.44 * (1. - down)
    } else {
        0.28 * stretch - 0.11 * brake + if run { 0.14 * phase.sin() } else { 0. }
    });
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
            V(0.421, 0.433 + 0.143 * curl, 0.737 - 0.115 * curl),
            COAT,
        )
    }
    // Tail bends from its base; the tip trails behind the stride.
    let tail = if walk || run || sleep || sit {
        (phase - 0.62).sin()
    } else {
        0.
    };
    if sit || sleep {
        let seated = [
            V(0.205, 0.422, -0.417),
            V(0.55, 0.112, -0.66),
            V(1.31, 0.05, -0.13),
            V(0.954 + tail * 0.113, 0.195 + tail * 0.043, 0.453),
        ];
        let curled = [
            V(0.842, 0.422, 0.),
            V(1.39, 0.19, 0.59),
            V(0.671, 0.106, 0.936),
            V(0.196, 0.151 + tail * 0.029, 0.95),
        ];
        let path = std::array::from_fn(|i| mix(seated[i], curled[i], tuck));
        let a = [0.109, 0.113, 0.087, 0.065];
        let b = [0.14, 0.13, 0.135, 0.105];
        c.tube(
            pose,
            path,
            std::array::from_fn(|i| a[i] + tuck * (b[i] - a[i])),
            1.,
            COAT,
        )
    } else {
        let tip = if run {
            V(0.11 + 0.15 * tail, 0.42 + 0.19 * tail, -1.408)
        } else {
            V(
                0.44 + tail * 0.264,
                0.975 + 0.144 * tail,
                -1.142 + 0.053 * tail,
            )
        };
        let tail_frame = body.scale(1. - 0.52 * curl);
        let side_shift = if run { 0. } else { az.cos().powi(6) };
        let tip = tip
            + V(
                (0.595 - 0.225 * tail) * side_shift,
                -0.351 * side_shift,
                0.273 * side_shift,
            );
        c.tube(
            tail_frame,
            [
                V(0., 0.09, -0.57),
                V(
                    0.112 + 1.056 * side_shift,
                    0.07,
                    -1.205 + 0.269 * side_shift,
                ),
                V(
                    0.066 + 0.335 * tail + side_shift * 1.052,
                    tip.1 + 0.19,
                    tip.2 - 0.248,
                ),
                tip,
            ],
            [0.105, 0.087, 0.072, 0.054],
            1.,
            COAT,
        )
    }
    let dizzy = if clip == Dizzy {
        pulse(t, 0.52, 0.65, 1.)
    } else {
        0.
    };
    let headpos = if sleep || curl_down {
        mix(
            V(0., 1.256 + breath, 0.239),
            V(-0.347, 0.471 + breath, 0.317),
            lower,
        )
    } else if sit {
        V(
            0.095 * lean - 0.095 * wash,
            1.256 + breath - paw * 0.056 - 0.133 * wash - dizzy * 0.219,
            0.239 + wash * 0.095,
        )
    } else {
        V(
            sway * 0.5,
            1.224 + bounce * 0.757
                - 0.75 * stretch
                - 0.281 * curl
                - duck
                - 0.109 * brake
                - 0.075 * hop,
            0.46 + 0.183 * stretch - 0.215 * curl - 0.069 * brake,
        )
    };
    let tilt = if sleep || curl_down {
        0.112 * lower
    } else {
        0.32 * lean
            + paw_side * 0.164 * paw
            + 0.14 * wash
            + 0.309 * dizzy
            + if clip == Sit { 0.057 * phase.sin() } else { 0. }
    };
    let nod = if sleep || curl_down {
        -0.144 + 0.231 * lower
    } else {
        -0.144
            + 0.18 * stretch
            + 0.222 * wash
            + 0.18 * dizzy
            + if run { 0.067 * phase.sin() } else { 0. }
    };
    let headframe = if portrait {
        Frame::root().scale(2.045).at(V(0., -0.119, 0.)).rz(0.092)
    } else {
        pose.at(headpos)
            .ry(face_shift - 0.29 * wash + 0.146 * lean - 0.17 * az.sin())
            .rx(nod)
            .rz(tilt)
    };
    let blink = match clip {
        Sleep => 1.,
        CurlUp => step(t, 0.32, 0.73),
        Stand => t * 1.25,
        Sit => pulse(t, 0.36, 0.43, 0.51),
        Wash => wash,
        Stretch => stretch,
        Roll => curl,
        Peek => pulse(t, 0.56, 0.644, 0.71),
        Dizzy => dizzy,
        _ => 0.,
    };
    if portrait {
        // Clear the body already drawn for the desktop rig.
        c = Studio::new(side, aa);
    }
    head(
        &mut c,
        headframe,
        blink,
        V(lean, 0.32 * lean, 0.),
        !sleep && !curl_down && clip != Stand,
        if clip == Sit {
            pulse(t, 0.6, 0.68, 0.78) * 0.165
        } else {
            0.
        },
    );
    if portrait {
        return c.finish(0.062);
    }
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
                if sit {
                    toe_pos = if front {
                        V(s * 0.216, 0.151, 0.472)
                    } else {
                        V(s * 0.339, 0.165, 0.064)
                    };
                    if !front {
                        c.oval(
                            pose.at(V(s * (0.36 - 0.18 * down), 0.344, -0.194)),
                            V(0.251, 0.303, 0.368),
                            DARK,
                        );
                    }
                }
                if front {
                    toe_pos.2 += 0.547 * stretch + 0.19 * brake;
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
                toe_pos = mix(toe_pos, V(s * 0.12, 0.27, 0.14), down);
                let reach = if front {
                    hop.max(if s == paw_side { paw } else { 0. })
                } else {
                    0.
                };
                let foot = pose.at(toe_pos).scale(1. + reach * 0.247);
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
