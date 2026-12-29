// SPDX-License-Identifier: LicenseRef-Inkstep-Artwork
// Copyright (c) 2026 Chi-An-Chen. All rights reserved. See ARTWORK.md.
//! Offline app icon. Use the desktop kitten's own geometry, not a screenshot.
use super::{head, Expression};
use crate::render::*;

fn tile(x: f32, y: f32) -> f32 {
    (x.abs().powf(4.9) + y.abs().powf(4.9)).powf(1. / 4.9) - 0.396
}

fn mix_layer(base: V, bgra: &[u8]) -> V {
    base * (1. - bgra[3] as f32 / 255.) + V(bgra[2] as f32, bgra[1] as f32, bgra[0] as f32)
}

pub fn render(n: usize) -> Vec<u8> {
    let mut studio = Studio::new(n, 2);
    let portrait = Frame::root()
        .at(V(-0.013, -0.125, 0.))
        .rz(0.115)
        .scale(1.40);
    head(
        &mut studio,
        portrait,
        Expression {
            look: V(0.12, 0.12, 0.),
            ..Expression::default()
        },
    );
    let cat = studio.finish(0.);
    let mut studio = Studio::new(n, 2);
    for s in [-1., 1.] {
        let paw = Frame::root().at(V(s * 0.554, -0.881, 0.)).rz(-s * 0.135);
        studio.oval(paw, V(0.222, 0.201, 0.205), soft(V(29., 28., 32.)));
        for toe in [-1.0f32, 0., 1.] {
            let pad = paw.at(V(toe * 0.123, -0.077 + toe.abs() * 0.022, 0.005));
            studio.oval(pad, V(0.10, 0.13, 0.172), soft(V(25., 24., 28.)));
        }
    }
    let paws = studio.finish(0.);
    let mut out = Vec::with_capacity(cat.len());
    let px = n as f32;
    let cream = V(255., 244., 207.);
    let apricot = V(249., 176., 91.);
    for j in 0..n {
        for i in 0..n {
            let x = (i as f32 + 0.5) / px - 0.5;
            let y = (j as f32 + 0.5) / px - 0.5;
            let d = tile(x, y);
            let a = (0.5 - d * px).clamp(0., 1.);
            let tile_shadow = 0.21 * (-tile(x, y - 0.015).max(0.) * 69.).exp();
            let idx = 4 * (j * n + i);
            let lighting = (0.38 + 1.1 * y + 0.28 * x + 0.60 * x * x).clamp(0., 1.);
            let mut bg = mix(cream, apricot, lighting);
            let rim = (-d.abs() * 285.).exp();
            bg = mix(bg, V(255., 255., 248.), rim * (0.58 - y));
            bg = bg * (1. - (0.08 + 0.12 * y) * (d.min(0.) * 50.).exp());
            let mut color = mix_layer(bg, &cat[idx..]);
            // A little ivory window sill runs behind the front paws.
            let edge = y - 0.236;
            let ledge = mix(
                V(255., 247., 219.),
                V(252., 213., 147.),
                (edge * 6.25).clamp(0., 1.),
            );
            let shadow = (1. - ((x.abs() - 0.153).hypot(edge - 0.038) * 8.6).min(1.)).powi(2);
            color = mix(
                color,
                ledge * (1. - shadow * 0.45),
                (0.5 + edge * px).clamp(0., 1.),
            );
            color = mix_layer(color, &paws[idx..]);
            let alpha = a + (1. - a) * tile_shadow;
            let alpha = (255. * alpha).round() as u8;
            let channel = |v: f32| ((v * a).round() as u8).min(alpha);
            out.extend([channel(color.2), channel(color.1), channel(color.0), alpha]);
        }
    }
    out
}
