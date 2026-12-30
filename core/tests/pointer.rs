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
fn click_changes_paw_without_flipping_tail_and_middle_pounces() {
    for x in [510., 1010.] {
        let mut mirror = None;
        for btn in [1, 2, 4, 3] {
            let mut cat = Engine::default();
            cat.update(Input {
                flags: PLAYFUL,
                buttons: btn,
                ..sample(0., x, 500.)
            });
            let o = cat.update(Input {
                flags: PLAYFUL,
                ..sample(0.07, x, 500.)
            });
            let flip = o.sprite & MIRROR != 0;
            assert_eq!(*mirror.get_or_insert(flip), flip);
            if btn >= 3 {
                assert!(is_clip(o, Pounce));
            } else {
                assert!(is_clip(o, Paw) || is_clip(o, OtherPaw));
                assert_eq!(is_clip(o, OtherPaw) ^ flip, btn == 2);
            }
        }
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
        assert_eq!(
            o.alpha, 0,
            "the first impulse cannot establish a short scroll"
        );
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
    for k in 0..((demo::DURATION + 1.) * 60.) as usize {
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
    for flags in [0, PLAYFUL, PLAYFUL | NO_SHAKE] {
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
        assert_eq!(dizzy, flags == PLAYFUL);
    }
}
#[test]
fn constrained_motion_retains_a_visible_coherent_silhouette() {
    let mut cat = Engine::default();
    let mut visible = 0;
    let mut max_jump: f64 = 0.;
    let mut prev = None;
    for n in 0..3600 {
        let t = n as f64 / 60.;
        let i = sample(
            t,
            1183. + 128. * (t * 3.3).sin() + 22. * (t * 7.7).sin(),
            188. + 55. * (t * 4.1).cos(),
        );
        let o = cat.update(i);
        verify(i, o);
        if o.alpha != 0 {
            if let Some((x, y)) = prev {
                max_jump = max_jump.max(f64::hypot(o.x - x, o.y - y));
            }
            prev = Some((o.x, o.y));
            visible += 1;
        } else {
            prev = None;
        }
    }
    println!("constrained visible {visible}/3600, largest step {max_jump:.2} pt");
    assert!(visible >= 3528 && max_jump < 26.);
}

#[test]
fn audition_does_not_disappear_when_cursor_was_in_the_middle() {
    let mut engine = Engine::default();
    let mut visible = 0;
    for n in 0..(demo::DURATION * 60.) as usize {
        let i = Input {
            command: if n == 0 { PREVIEW } else { 0 },
            ..sample(n as f64 / 60., 720., 445.)
        };
        let o = engine.update(i);
        verify(i, o);
        visible += usize::from(o.alpha > 0);
    }
    assert_eq!(visible, (demo::DURATION * 60.) as usize);
}
#[test]
fn native_drag_edges_win_over_coalesced_positions() {
    let mut cat = Engine::default();
    let i = Input {
        buttons: 1,
        ..sample(1., 360., 420.)
    };
    cat.update(i);
    assert_eq!(
        cat.update(Input {
            flags: DRAGGING,
            now: 1.02,
            ..i
        })
        .alpha,
        0
    );
    assert_eq!(
        cat.update(Input {
            buttons: 0,
            now: 1.06,
            ..i
        })
        .alpha,
        0
    );
}

#[test]
fn resting_near_a_boundary_cannot_trap_the_kitten_at_sixty_hz() {
    for (x, y) in [(0., 590.), (1440., 350.), (200., 825.), (331., 153.)] {
        let mut cat = Engine::default();
        cat.update(Input {
            flags: PLAYFUL,
            ..sample(100., x, y)
        });
        let mut i = Input {
            flags: PLAYFUL,
            ..sample(100.016, 108., 536.)
        };
        loop {
            let o = cat.update(i);
            verify(i, o);
            if o.next_ms == 0 {
                assert!(is_clip(o, Sleep));
                break;
            }
            i.now += o.next_ms as f64 / 1000.;
            assert!(i.now <= 125., "stuck after {x},{y}: {o:?}");
        }
    }
}
#[test]
fn a_noisy_sensor_still_allows_sleep() {
    for flags in [0, PLAYFUL] {
        let mut cat = Engine::default();
        for k in 0..1800 {
            let i = Input {
                flags,
                ..sample(k as f64 / 60., 300. + (k % 4) as f64, 400.)
            };
            let o = cat.update(i);
            verify(i, o);
            if k >= 1440 {
                assert_eq!(o.next_ms, 0);
                assert_eq!(is_clip(o, Sleep), flags == PLAYFUL);
            }
        }
    }
}

#[test]
fn pointer_released_after_crossing_the_dock_stays_clear() {
    let mut cat = Engine::default();
    cat.update(Input {
        buttons: 1,
        ..sample(1., 460., 500.)
    });
    cat.update(Input {
        buttons: 1,
        flags: DRAGGING,
        ..sample(1.02, 500., 560.)
    });
    cat.update(Input {
        buttons: 1,
        flags: INHIBITED,
        ..sample(1.3, 500., 880.)
    });
    let released = cat.update(sample(1.35, 510., 800.));
    assert_eq!(released.alpha, 0);
    assert!(cat.update(sample(1.5, 549., 804.)).alpha > 0);
}
#[test]
fn wheel_cooldown_schedules_its_own_wake_for_deliberate_motion() {
    let mut cat = Engine::default();
    cat.update(Input {
        scroll: 1.,
        ..sample(1., 500., 500.)
    });
    let early = cat.update(sample(1.18, 600., 500.));
    assert!(early.next_ms > 0 && early.next_ms <= 42);
    assert_eq!(early.alpha, 0);
    assert!(
        cat.update(sample(1.18 + early.next_ms as f64 / 1000., 600., 500.))
            .alpha
            > 0
    );
}

#[test]
fn dozing_eyes_open_on_a_nudge_and_rapid_moves_cancel_the_wake() {
    let mut cat = Engine::default();
    let i = Input {
        flags: PLAYFUL,
        ..sample(0., 465., 365.)
    };
    cat.update(i);
    let s = cat.update(Input { now: 26., ..i });
    assert!(is_clip(s, Sleep));
    let w = cat.update(Input {
        now: 27.,
        x: 483.,
        ..i
    });
    assert!(is_clip(w, CurlUp));
    let r = cat.update(Input {
        now: 27.035,
        x: 319.,
        ..i
    });
    assert!(!is_clip(r, CurlUp));
    verify(Input { x: 319., ..i }, r);
}
#[test]
fn random_stops_at_all_edges_eventually_stop_drawing() {
    let mut seed: u32 = 77;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as f64 / u32::MAX as f64
    };
    for n in 0..1000 {
        let mut cat = Engine::default();
        let mut i = Input {
            flags: PLAYFUL,
            scale: [1., 1.25, 1.5, 2.][n % 4],
            size: (n % 3) as u32,
            ..sample(10., 700., 260.)
        };
        for _ in 0..12 {
            i.x = (random() * 1600. - 80.).clamp(0., 1440.);
            i.y = (random() * 1050. - 80.).clamp(30., 860.);
            i.now += 0.016;
            let o = cat.update(i);
            verify(i, o);
        }
        loop {
            let o = cat.update(i);
            verify(i, o);
            if o.next_ms == 0 {
                assert!(is_clip(o, Sleep), "failed {n} {o:?}");
                break;
            }
            assert!(i.now < 36., "stuck {n} {o:?}");
            i.now += o.next_ms as f64 * 0.001;
        }
    }
}

#[test]
fn display_hint_changes_only_moving_deadlines_including_during_fade_in() {
    for (flags, ms) in [(0, 16), (FAST_90, 11), (FAST_120, 8)] {
        let p = Input {
            flags,
            ..sample(0., 500., 420.)
        };
        let mut e = Engine::default();
        e.update(p);
        let moving = e.update(Input {
            now: 0.02,
            x: 470.,
            ..p
        });
        assert_eq!(moving.next_ms, ms);
        assert!((1..255).contains(&moving.alpha));

        let mut e = Engine::default();
        let start = e.update(Input {
            command: PREVIEW,
            ..p
        });
        assert!(start.preview && start.next_ms == 30);
        for now in [2., 4.] {
            let active = e.update(Input { now, ..p });
            assert!(active.preview && active.next_ms == ms);
        }
        assert_eq!(e.update(Input { now: 5.2, ..p }).next_ms, 30);
    }
}

#[test]
fn preview_response_matches_the_real_spring_for_a_step_away_from_the_cat() {
    for mode in [0, PLAYFUL] {
        let mut last = 0.;
        for response in [RESPONSE_SOFT, 0, RESPONSE_SNAPPY] {
            let flags = mode | response;
            let mut e = Engine::default();
            let start = e.update(Input {
                flags,
                ..sample(0., 300., 420.)
            });
            // Two packets can have the same timestamp. The cat starts at
            // rest and has no time to react until the following sample.
            let moved = Input {
                flags,
                ..sample(0., 150., 420.)
            };
            assert_eq!(e.update(moved).x, start.x);
            let out = e.update(Input { now: 0.05, ..moved });
            let progress = response_progress(flags, 0.05);
            assert!(progress > last);
            last = progress;
            let goal_x = moved.x + 54.;
            let expected = start.x + (goal_x - start.x) * progress;
            assert_eq!(out.x, expected.round());
            assert_eq!(response_progress(flags, 0.), 0.);
            assert_eq!(response_progress(flags, 30.), 1.);
        }
    }
}

#[test]
fn ordinary_stops_brake_once_without_backtracking_or_boundary_flicker() {
    for (hz, flags) in [(60, 0), (90, FAST_90), (120, FAST_120)] {
        let mut cat = Engine::default();
        let mut peak = 0_f64;
        let mut final_x = 0.;
        let mut braking = false;
        for k in 0..=hz * 2 {
            let t = k as f64 / hz as f64;
            let i = Input {
                flags,
                ..sample(t, 300. + 400. * t.min(1.), 420.)
            };
            let o = cat.update(i);
            verify(i, o);
            assert!(o.alpha > 0);
            if t >= 1. {
                peak = peak.max(o.x);
                final_x = o.x;
                braking |= is_clip(o, Brake);
                if braking {
                    assert!(!is_clip(o, Walk) && !is_clip(o, Run));
                }
            }
        }
        assert!(
            braking && peak - final_x <= 4.,
            "backstep of {} at {hz} Hz",
            peak - final_x
        );
    }
}

#[test]
fn steering_agrees_at_common_times_under_uneven_sampling() {
    // The synthetic corner path in examples/cadence.rs. Compare locations
    // only at shared 30 Hz timestamps, jittering intermediate samples ±30%.
    let run = |hz: u32, flags: u32, jitter: bool| {
        let mut e = Engine::default();
        let mut positions = Vec::new();
        for k in 0..hz * 30 {
            let shared = k % (hz / 30) == 0;
            let offset = if jitter && !shared {
                0.30 * (f64::from(k) * 23.29).cos()
            } else {
                0.
            };
            let t = (f64::from(k) + offset) / f64::from(hz);
            let i = Input {
                flags,
                now: t,
                x: 1471. + 128. * (t * 3.3).sin() + 22. * (t * 7.7).sin(),
                y: 158. + 55. * (t * 4.1).cos(),
                scale: 1.,
                right: 1728.,
                bottom: 1010.,
                size: 1,
                ..Default::default()
            };
            let out = e.update(i);
            verify(i, out);
            assert!(out.alpha > 0, "hidden at {hz} Hz after {t:.3}s");
            if shared {
                positions.push((out.x, out.y));
            }
        }
        positions
    };
    let reference = run(60, 0, false);
    for (hz, flags) in [(60, 0), (90, FAST_90), (120, FAST_120)] {
        for jitter in [false, true] {
            let samples = run(hz, flags, jitter);
            let mean = samples
                .iter()
                .zip(&reference)
                .map(|(&(x, y), &(a, b))| (x - a).hypot(y - b))
                .sum::<f64>()
                / samples.len() as f64;
            println!("{hz} Hz, jitter {jitter}, mean separation {mean:.3} pt");
            assert!(mean < 4.);
        }
    }
}

#[test]
fn sub_point_movements_still_register_deliberate_gestures() {
    for hz in [60, 90, 120, 240] {
        for expected in [Pet, ChaseTail, Dizzy] {
            let mut e = Engine::default();
            let mut seen = false;
            for n in 0..=hz * 3 {
                let t = f64::from(n) / f64::from(hz);
                let elapsed = (t - 1.).max(0.);
                let (dx, dy) = match expected {
                    // 14 pt at 50 pt/s, then wait for the gentle touch.
                    Pet => ((elapsed * 50.).min(14.), 0.),
                    ChaseTail => {
                        let a = elapsed.min(1.55) * std::f64::consts::TAU / 1.55;
                        (24. * (a.cos() - 1.), 24. * a.sin())
                    }
                    // Reverse every 200 ms over a 40 pt range.
                    Dizzy => (200. * (0.2 - (elapsed % 0.4 - 0.2).abs()), 0.),
                    _ => unreachable!(),
                };
                let i = Input {
                    flags: PLAYFUL,
                    ..sample(t, 465. + dx, 365. + dy)
                };
                let out = e.update(i);
                verify(i, out);
                if is_clip(out, expected) {
                    seen = true;
                    break;
                }
                assert!(![Pet, ChaseTail, Dizzy].iter().any(|&c| is_clip(out, c)));
            }
            assert!(seen, "missed {expected:?} at {hz} Hz");
        }
    }
}
