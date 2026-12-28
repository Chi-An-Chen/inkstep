use inkstep_core::{
    art::{
        Clip::{self, *},
        CLIPS, MIRROR,
    },
    *,
};

fn sample(t: f64, x: f64, y: f64) -> Input {
    Input {
        now: t,
        x,
        y,
        top: 30.,
        left: 0.,
        right: 1440.,
        bottom: 860.,
        size: 1,
        scale: 1.,
        ..Default::default()
    }
}
fn verify(i: Input, o: Output) {
    if o.alpha == 0 {
        return;
    }
    let edge = o.side as f64;
    assert!(
        o.x >= i.left && o.y >= i.top && o.x + edge <= i.right && o.y + edge <= i.bottom,
        "outside display: {i:?} {o:?}"
    );
    let dx = (o.x - i.x).max(i.x - (o.x + edge));
    let dy = (o.y - i.y).max(i.y - (o.y + edge));
    assert!(
        dx >= 48. * i.scale || dy >= 20. * i.scale,
        "covers cursor or line: {i:?} {o:?}"
    );
}
fn is_clip(out: Output, clip: Clip) -> bool {
    let id = out.sprite & !MIRROR;
    let first = clip.sprite(0, 0, false);
    out.alpha > 0 && (first..first + clip.frames() * clip.directions()).contains(&id)
}
#[test]
fn drag_stays_hidden_until_meaningful_movement() {
    for btn in [1, 2, 4] {
        let mut cat = Engine::default();
        cat.update(sample(0., 500., 500.));
        cat.update(Input {
            buttons: btn,
            ..sample(0.1, 500., 500.)
        });
        for k in 1..110 {
            let i = Input {
                buttons: btn,
                ..sample(0.1 + 0.01 * k as f64, 500. + 5. * k as f64, 500.)
            };
            assert_eq!(cat.update(i).alpha, 0);
        }
        for k in 0..10 {
            assert_eq!(
                cat.update(sample(2. + k as f64, 1045. + k as f64, 500.))
                    .alpha,
                0
            )
        }
        assert!(cat.update(sample(12., 1100., 500.)).alpha > 0);
    }
}
#[test]
fn click_flips_paw_and_middle_pounces() {
    for (btn, action, mirror) in [
        (1, Paw, false),
        (2, Paw, true),
        (4, Pounce, false),
        (3, Pounce, false),
    ] {
        let mut cat = Engine::default();
        cat.update(Input {
            buttons: btn,
            ..sample(0., 500., 500.)
        });
        let out = cat.update(sample(0.071, 500., 500.));
        assert!(is_clip(out, action));
        assert_eq!(out.sprite & MIRROR != 0, mirror);
    }
}
#[test]
fn down_does_not_start_a_new_animation_on_a_parked_cat() {
    let mut cat = Engine::default();
    cat.update(sample(0., 320., 300.));
    cat.update(sample(10., 320., 300.));
    let o = cat.update(Input {
        buttons: 1,
        ..sample(10.2, 320., 300.)
    });
    assert_eq!(o.alpha, 0);
}
#[test]
fn across_monitors_negative_coordinates_mixed_scaling_and_corner_pressure() {
    let mut cat = Engine::default();
    let mut visible = 0;
    for n in 0..6000 {
        let d = [1., 1.25, 1.5, 2., 3.][n / 1200];
        let k = (n % 1200) as f64;
        let (x, y) = match k as i32 {
            0..200 => (0., k * 9.6),
            200..400 => ((k - 200.) * 5.4, 1920.),
            400..600 => (1080., (600. - k) * 9.6),
            600..800 => ((800. - k) * 5.4, 0.),
            _ => (
                540. + (k * 0.05).sin() * 530.,
                960. + (k * 0.047).cos() * 913.,
            ),
        };
        let i = Input {
            now: n as f64 / 60.,
            x: x - 1080.,
            y: y - 360.,
            left: -1080.,
            top: -360.,
            right: 0.,
            bottom: 1560.,
            scale: d,
            size: 2,
            flags: PLAYFUL,
            ..Default::default()
        };
        let o = cat.update(i);
        verify(i, o);
        visible += usize::from(o.alpha > 0);
    }
    assert!(visible > 5400, "{visible}/6000 frames visible");
}
#[test]
fn both_modes_eventually_stop_redrawing_and_wake() {
    for flags in [0, PLAYFUL] {
        let mut cat = Engine::default();
        let mut i = Input {
            flags,
            ..sample(0., 410., 410.)
        };
        let mut seen_sleep = false;
        let mut n = 0;
        loop {
            let out = cat.update(i);
            verify(i, out);
            seen_sleep |= is_clip(out, Sleep);
            n += 1;
            if out.next_ms == 0 {
                assert_eq!(flags == PLAYFUL, out.alpha > 0);
                break;
            }
            i.now += out.next_ms as f64 * 0.001;
            assert!(i.now < 25. && n < 500);
        }
        assert_eq!(seen_sleep, flags == PLAYFUL);
        i.now += 60.;
        i.x += 100.;
        let o = cat.update(i);
        assert_ne!(o.next_ms, 0);
    }
}
#[test]
fn slide_while_dragging_to_another_monitor_and_release() {
    let mut cat = Engine::default();
    cat.update(Input {
        buttons: 1,
        ..sample(0., 500., 500.)
    });
    cat.update(Input {
        buttons: 1,
        ..sample(0.1, 488., 500.)
    });
    let i = Input {
        buttons: 1,
        scale: 2.,
        left: -1960.,
        right: 0.,
        ..sample(0.15, -88., 500.)
    };
    assert_eq!(cat.update(i).alpha, 0);
    assert_eq!(
        cat.update(Input {
            buttons: 0,
            now: 0.17,
            ..i
        })
        .alpha,
        0
    );
}
#[test]
fn scrolling_quiet_and_playful() {
    for flags in [0, PLAYFUL] {
        let mut cat = Engine::default();
        let mut i = Input {
            scroll: 1.,
            flags,
            ..sample(1., 444., 440.)
        };
        let o = cat.update(i);
        assert_eq!(is_clip(o, Roll), flags != 0);
        for n in 1..100 {
            i.now += 0.01;
            let o = cat.update(i);
            if n > 50 {
                assert_eq!(o.alpha, 0)
            }
        }
    }
}
#[test]
fn preview_is_finite_and_shows_every_action() {
    let mut cat = Engine::default();
    let mut seen = vec![];
    for k in 0..900 {
        let i = Input {
            command: if k == 0 { PREVIEW } else { 0 },
            ..sample(k as f64 / 60., 1395., 64.)
        };
        let o = cat.update(i);
        verify(i, o);
        if o.preview {
            for c in CLIPS {
                if is_clip(o, c) && !seen.contains(&c) {
                    seen.push(c)
                }
            }
        } else {
            assert!(i.now >= demo::DURATION)
        }
    }
    assert_eq!(seen.len(), CLIPS.len(), "{seen:?}");
}
#[test]
fn pause_or_inhibit_wins() {
    for flag in [PAUSED, INHIBITED] {
        let mut cat = Engine::default();
        let i = Input {
            command: PREVIEW,
            ..sample(0., 65., 65.)
        };
        assert!(cat.update(i).preview);
        let o = cat.update(Input { flags: flag, ..i });
        assert_eq!((o.next_ms, o.alpha, o.preview), (0, 0, false));
    }
}
#[test]
fn zero_or_invalid_screens_never_leave_a_stuck_overlay() {
    for bad in [
        Input::default(),
        Input {
            scale: f64::NAN,
            ..sample(0., 22., 33.)
        },
        Input {
            right: 12.,
            ..sample(0., 22., 33.)
        },
    ] {
        assert_eq!(Engine::default().update(bad).alpha, 0);
    }
}

#[test]
fn jitter_does_not_move_a_resting_kitten() {
    let mut cat = Engine::default();
    let mut anchor = None;
    for n in 0..300 {
        let i = Input {
            flags: PLAYFUL,
            ..sample(n as f64 / 60., 300. + (n % 4) as f64, 400.)
        };
        let o = cat.update(i);
        verify(i, o);
        if n > 61 {
            assert!(o.alpha > 0);
            assert_eq!(*anchor.get_or_insert((o.x, o.y)), (o.x, o.y))
        }
    }
}
#[test]
fn fast_reversal_does_not_make_the_kitten_vanish_for_most_of_the_time() {
    let mut cat = Engine::default();
    let mut visible = 0;
    let mut max_blank = 0;
    let mut blank = 0;
    for j in 0..2400 {
        let t = j as f64 / 60.;
        let i = sample(
            t,
            700. + 450. * (2.1 * t).sin(),
            420. + 90. * (2.7 * t).sin(),
        );
        let o = cat.update(i);
        verify(i, o);
        if o.alpha > 0 {
            visible += 1;
            blank = 0;
        } else {
            blank += 1;
            max_blank = blank.max(max_blank);
        }
    }
    println!("visible {visible}/2400, longest gap {max_blank} frames");
    assert!(visible > 2200 && max_blank <= 15);
}
#[test]
fn shake_only_on_repeated_swipes_in_playful_mode() {
    for flags in [0, PLAYFUL] {
        let mut cat = Engine::default();
        let mut dizzy = false;
        for j in 0..90 {
            let t = j as f64 / 60.;
            let i = Input {
                flags,
                ..sample(t, 560. + 56. * (t * 24.).sin(), 415.)
            };
            let o = cat.update(i);
            verify(i, o);
            dizzy |= is_clip(o, Dizzy);
        }
        assert_eq!(dizzy, flags != 0);
    }
}
