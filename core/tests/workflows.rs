//! Synthetic pointer traces. Only input edges and requested timers drive
//! the engine. Extra polling would mask a missing wake-up after the last event.
use inkstep_core::{
    art::{Clip, MIRROR},
    Engine, Input, Output, DRAGGING, FADE_LONG, FADE_SHORT, FAST_120, FAST_90, INHIBITED,
    NO_CIRCLE, NO_EDGE, NO_PET, NO_ROLL, NO_SHAKE, NO_TAP, PLAYFUL,
};

fn desktop(flags: u32) -> Input {
    Input {
        x: 465.,
        y: 365.,
        top: 30.,
        right: 1440.,
        bottom: 860.,
        scale: 1.,
        size: 1,
        flags,
        ..Input::default()
    }
}

fn showing(o: Output, clip: Clip) -> bool {
    let first = clip.sprite(0, 0, false);
    o.alpha > 0
        && (first..first + clip.frames() * clip.directions()).contains(&(o.sprite & !MIRROR))
}

#[derive(Default)]
struct Trace {
    engine: Engine,
    held: Input,
    due: Option<u64>,
    frames: Vec<(u64, Output)>,
}

impl Trace {
    fn start(i: Input) -> Self {
        let mut trace = Self::default();
        trace.tick(0, i);
        trace
    }

    fn tick(&mut self, ms: u64, mut i: Input) -> Output {
        i.now = ms as f64 / 1000.;
        let o = self.engine.update(i);
        if o.alpha > 0 {
            let side = f64::from(o.side);
            let dx = (o.x - i.x).max(i.x - o.x - side);
            let dy = (o.y - i.y).max(i.y - o.y - side);
            assert!(
                o.x >= i.left && o.y >= i.top && o.x + side <= i.right && o.y + side <= i.bottom,
                "off screen at {ms} ms: {i:?} {o:?}"
            );
            assert!(
                dx >= 48. * i.scale || dy >= 20. * i.scale,
                "pointer covered at {ms} ms: {i:?} {o:?}"
            );
        }
        self.held = Input {
            scroll: 0.,
            command: 0,
            ..i
        };
        // The desktop hosts retain an earlier pending deadline when events
        // arrive between frames. A zero delay cancels that deadline outright.
        let next = ms + u64::from(o.next_ms);
        self.due = (o.next_ms > 0).then_some(next.min(self.due.unwrap_or(next)));
        self.frames.push((ms, o));
        o
    }

    fn wait_until(&mut self, ms: u64) -> Output {
        while let Some(due) = self.due.filter(|&due| due <= ms) {
            self.due = None;
            self.tick(due, self.held);
        }
        self.frames.last().unwrap().1
    }

    fn event(&mut self, ms: u64, i: Input) -> Output {
        self.wait_until(ms);
        self.tick(ms, i)
    }
}

#[test]
fn quiet_reading_survives_clicks_and_small_corrections() {
    let p = desktop(0);
    for buttons in [0, 1, 2, 4] {
        let mut trace = Trace::start(p);
        let parked = trace.wait_until(3300);
        assert_eq!((parked.alpha, parked.next_ms), (0, 0));
        let start = trace.frames.len();
        if buttons != 0 {
            trace.event(3400, Input { buttons, ..p });
            trace.event(3460, p);
        }
        for (ms, dx) in [(3500, 12.), (3540, 4.), (3600, 19.)] {
            trace.event(ms, Input { x: p.x + dx, ..p });
        }
        trace.wait_until(4000);
        for (ms, o) in &trace.frames[start..] {
            assert_eq!(o.alpha, 0, "button {buttons} disturbed reading at {ms} ms");
        }
        let awake = trace.event(4016, Input { x: p.x + 24., ..p });
        assert!(awake.alpha > 0 && awake.next_ms > 0);
    }
}

#[test]
fn quiet_context_click_keeps_the_menu_clear() {
    let p = desktop(0);
    let mut trace = Trace::start(p);
    assert!(trace.wait_until(1000).alpha > 0);
    let start = trace.frames.len();
    trace.event(1010, Input { buttons: 2, ..p });
    trace.event(1060, p);
    trace.wait_until(1800);
    assert!(trace.frames[start..].iter().all(|(_, o)| o.alpha == 0));
}

#[test]
fn double_click_does_not_flash_a_standing_pose_between_paw_frames() {
    let p = desktop(PLAYFUL);
    let mut trace = Trace::start(p);
    assert!(showing(trace.wait_until(1000), Clip::Sit));
    let start = trace.frames.len();
    let down = Input { buttons: 1, ..p };
    trace.event(1010, down);
    trace.event(1060, p);
    trace.event(1150, down);
    trace.event(1200, p);
    let clicks = &trace.frames[start..];
    assert!(clicks
        .iter()
        .any(|&(_, o)| showing(o, Clip::Paw) || showing(o, Clip::OtherPaw)));
    for &(ms, o) in clicks {
        assert!(!showing(o, Clip::Stand), "snapped to standing at {ms} ms");
    }
}

#[test]
fn continuous_scrolling_never_starts_a_roll_even_on_the_first_impulse() {
    for mode in [0, PLAYFUL] {
        let p = desktop(mode);
        let mut trace = Trace::start(p);
        for n in 0..38 {
            let scroll = if n < 25 { 1. } else { 0.2 };
            trace.event(1000 + n * 28, Input { scroll, ..p });
        }
        assert_eq!(trace.wait_until(2700).alpha, 0);
        for (ms, o) in trace.frames {
            assert!(!showing(o, Clip::Roll), "long scroll rolled at {ms} ms");
        }
    }
}

#[test]
fn short_scroll_waits_for_the_end_and_wakes_without_more_mouse_input() {
    for mode in [0, PLAYFUL, PLAYFUL | NO_ROLL] {
        let p = desktop(mode);
        let mut trace = Trace::start(p);
        let wheel = Input { scroll: -1., ..p };
        trace.event(1000, wheel);
        trace.event(1024, wheel);
        trace.wait_until(1524);
        let first = trace.frames.iter().find(|&&(_, o)| showing(o, Clip::Roll));
        if mode == PLAYFUL {
            assert!(
                first.is_some_and(|&(ms, _)| ms > 1024),
                "first roll: {first:?}"
            );
        } else {
            assert!(first.is_none());
        }
    }
}

#[test]
fn switching_to_an_excluded_app_cancels_a_pending_scroll_reaction() {
    let p = desktop(PLAYFUL);
    let mut trace = Trace::start(p);
    trace.event(1000, Input { scroll: 1., ..p });
    let excluded = Input {
        flags: PLAYFUL | INHIBITED,
        ..p
    };
    let start = trace.frames.len();
    trace.event(1020, excluded);
    trace.event(
        1050,
        Input {
            x: p.x + 32.,
            ..excluded
        },
    );
    trace.wait_until(1300);
    assert!(trace.frames[start..]
        .iter()
        .all(|(_, o)| o.alpha == 0 && o.next_ms == 0));
    trace.event(1310, p);
    assert!(trace.wait_until(1800).alpha > 0);
    assert!(!trace.frames[start..]
        .iter()
        .any(|&(_, o)| showing(o, Clip::Roll)));
}

#[test]
fn nudge_toward_a_sleeping_cat_makes_room_before_waking() {
    for size in 0..=2 {
        for x in [465., 975.] {
            let p = Input {
                x,
                size,
                ..desktop(PLAYFUL)
            };
            let mut trace = Trace::start(p);
            let asleep = trace.wait_until(26000);
            assert!(showing(asleep, Clip::Sleep));
            let toward = (asleep.x + f64::from(asleep.side) / 2. - x).signum();
            trace.event(
                27000,
                Input {
                    x: x + 30. * toward,
                    ..p
                },
            );
            assert!(trace.wait_until(27100).alpha > 0, "size {size}, x {x}");
        }
    }
}

#[test]
fn selection_across_app_and_dpi_boundaries_stays_hidden_until_release_and_motion() {
    for mode in [0, PLAYFUL] {
        let p = desktop(mode);
        let mut trace = Trace::start(p);
        trace.event(100, Input { buttons: 1, ..p });
        for n in 1..=25 {
            trace.event(
                100 + n * 16,
                Input {
                    buttons: 1,
                    flags: mode | DRAGGING,
                    x: p.x - 18. * n as f64,
                    ..p
                },
            );
        }
        trace.event(
            516,
            Input {
                buttons: 1,
                flags: mode | INHIBITED,
                x: 1.,
                ..p
            },
        );
        let other = Input {
            left: -1920.,
            right: 0.,
            top: -300.,
            bottom: 750.,
            scale: 1.5,
            x: -24.,
            y: 361.,
            ..p
        };
        for n in 0..=40 {
            trace.event(
                532 + n * 16,
                Input {
                    buttons: 1,
                    flags: mode | DRAGGING,
                    x: other.x - 47. * n as f64,
                    ..other
                },
            );
        }
        trace.event(1200, Input { x: -1904., ..other });
        trace.event(1232, Input { x: -1910., ..other });
        trace.wait_until(1600);
        for &(ms, o) in trace.frames.iter().filter(|&&(ms, _)| ms >= 116) {
            assert_eq!(o.alpha, 0, "flashed during selection at {ms} ms");
        }
        assert!(trace.event(1616, Input { x: -1830., ..other }).alpha > 0);
        // Move along the far edge and back onto the primary display.
        for n in 1..=30 {
            trace.event(
                1616 + n * 16,
                Input {
                    x: -1830.,
                    y: other.y - 22. * n as f64,
                    ..other
                },
            );
        }
        for n in 1..=60 {
            trace.event(
                2096 + n * 16,
                Input {
                    x: -1830. + 30. * n as f64,
                    y: -299. + 5.5 * n as f64,
                    ..other
                },
            );
        }
        trace.event(3072, Input { x: 1., y: 31., ..p });
        assert!(trace.wait_until(3500).alpha > 0);
    }
}

fn seen(trace: &Trace, clip: Clip) -> bool {
    trace.frames.iter().any(|&(_, o)| showing(o, clip))
}

#[test]
fn touch_is_deliberate_and_drag_takes_priority() {
    for (mode, dx, trigger) in [
        (PLAYFUL, 14., true),
        (PLAYFUL, -14., false),
        (PLAYFUL | NO_PET, 14., false),
        (
            PLAYFUL | NO_TAP | NO_ROLL | NO_CIRCLE | NO_EDGE | NO_SHAKE,
            14.,
            true,
        ),
        (0, 14., false),
    ] {
        let p = desktop(mode);
        let mut tr = Trace::start(p);
        let resting = tr.wait_until(1150);
        assert!(showing(resting, Clip::Sit));
        for k in 1..=14 {
            tr.event(
                1150 + k * 20,
                Input {
                    x: p.x + dx * k as f64 / 14.,
                    ..p
                },
            );
        }
        tr.wait_until(1810);
        assert_eq!(seen(&tr, Clip::Pet), trigger);
        if trigger {
            let posed = tr.frames.last().unwrap().1;
            assert_eq!((posed.x, posed.y), (resting.x, resting.y));
            let drag = Input {
                buttons: 1,
                x: p.x + dx,
                ..p
            };
            tr.event(1812, drag);
            assert_eq!(
                tr.event(
                    1825,
                    Input {
                        flags: mode | DRAGGING,
                        ..drag
                    }
                )
                .alpha,
                0
            );
            assert_eq!(tr.event(1860, p).alpha, 0);
        }
    }
}

#[test]
fn tap_a_sleeping_kitten_then_let_it_doze_off_again() {
    let p = desktop(PLAYFUL);
    let mut tr = Trace::start(p);
    let asleep = tr.wait_until(24500);
    assert!(showing(asleep, Clip::Sleep));
    let press = tr.event(25000, Input { buttons: 1, ..p });
    assert_eq!((press.sprite, press.alpha), (asleep.sprite, asleep.alpha));
    assert!(showing(tr.event(25075, p), Clip::Drowse));
    assert!(showing(tr.wait_until(26200), Clip::Sleep));
    assert_eq!(tr.due, None);
    tr.event(26500, Input { buttons: 1, ..p });
    assert!(showing(tr.event(26550, p), Clip::Sleep));
}

#[test]
fn edge_peek_only_appears_beside_a_safe_edge_and_cancels() {
    for (mode, x, y, expected) in [
        (PLAYFUL, 3., 500., true),
        (PLAYFUL, 1438., 500., true),
        (PLAYFUL | NO_EDGE, 1438., 500., false),
        (PLAYFUL, 4., 45., false),
        (PLAYFUL, 391., 500., false),
        (0, 3., 500., false),
    ] {
        let p = Input {
            x,
            y,
            ..desktop(mode)
        };
        let mut tr = Trace::start(p);
        tr.wait_until(1100);
        assert_eq!(seen(&tr, Clip::EdgePeek), expected);
        if expected {
            let peek = tr.frames.last().unwrap().1;
            assert!(peek.x <= 1. || peek.x + peek.side as f64 >= p.right - 1.);
            assert_eq!(tr.event(1110, Input { buttons: 1, ..p }).alpha, 0);
            assert_eq!(tr.event(1130, p).alpha, 0);
        }
    }
}

#[test]
fn rounded_gestures_need_a_full_turn_and_a_cooldown() {
    for mode in [PLAYFUL, PLAYFUL | NO_CIRCLE, 0] {
        for direction in [-1., 1.] {
            let p = desktop(mode);
            let mut tr = Trace::start(p);
            let circle = |angle: f64| Input {
                x: p.x + 40. * (angle.cos() - 1.),
                y: p.y + 40. * angle.sin(),
                ..p
            };
            for k in 0..=50 {
                tr.event(
                    200 + k * 16,
                    circle(direction * std::f64::consts::TAU * k as f64 / 50.),
                );
                if k < 40 {
                    assert!(!seen(&tr, Clip::ChaseTail));
                }
            }
            assert_eq!(seen(&tr, Clip::ChaseTail), mode == PLAYFUL);
            assert!(!seen(&tr, Clip::Dizzy));
            tr.wait_until(3000);
            tr.frames.clear();
            for k in 0..=50 {
                tr.event(
                    3100 + k * 16,
                    circle(direction * std::f64::consts::TAU * k as f64 / 50.),
                );
            }
            assert!(!seen(&tr, Clip::ChaseTail));
        }
    }
}

#[test]
fn a_single_rest_has_at_most_one_diversion_but_the_rotation_is_varied() {
    use Clip::*;
    let mut p = desktop(PLAYFUL);
    let mut tr = Trace::start(p);
    let choices = [Wash, Loaf, Peek, Knead, Stretch, Yawn];
    let mut observed = Vec::new();
    for k in 0..8 {
        let start = 12000 * k;
        if k > 0 {
            p.y += 12.;
            tr.event(start, p);
        }
        tr.wait_until(start + 11050);
        let seen_here: Vec<_> = choices
            .iter()
            .copied()
            .filter(|&clip| seen(&tr, clip))
            .collect();
        assert!(seen_here.len() <= 1, "too many diversions: {seen_here:?}");
        observed.extend(seen_here);
        tr.frames.clear();
    }
    for c in choices {
        assert!(observed.contains(&c), "{c:?} missing from {observed:?}");
    }
}

#[test]
fn a_burst_then_a_stop_can_trigger_a_hunt_or_flick_but_never_both() {
    let p = desktop(PLAYFUL);
    let mut clips = Vec::new();
    for step in [9., 10., 11., 13., 16., 19., 25., 30.] {
        let mut tr = Trace::start(p);
        for k in 1..=24 {
            tr.event(
                16 * k,
                Input {
                    x: p.x + k as f64 * step,
                    ..p
                },
            );
        }
        tr.wait_until(4800);
        let hunt = seen(&tr, Clip::Hunt);
        let flick = seen(&tr, Clip::ShakePaw);
        assert!(!(hunt && flick));
        if hunt {
            clips.push(Clip::Hunt);
        }
        if flick {
            clips.push(Clip::ShakePaw);
        }
    }
    assert!(
        clips.contains(&Clip::Hunt) && clips.contains(&Clip::ShakePaw),
        "{clips:?}"
    );
}

#[test]
fn trackpad_momentum_cancels_a_pending_roll() {
    let p = desktop(PLAYFUL);
    let mut tr = Trace::start(p);
    tr.event(1000, Input { scroll: 1., ..p });
    tr.event(
        1080,
        Input {
            flags: PLAYFUL | inkstep_core::MOMENTUM,
            scroll: 0.3,
            ..p
        },
    );
    tr.event(1090, p);
    assert_eq!(tr.wait_until(2000).alpha, 0);
    assert!(!seen(&tr, Clip::Roll));
}

#[test]
fn interruptions_keep_the_idle_rotation_and_rate_limits_but_cancel_pending_input() {
    let p = desktop(PLAYFUL);
    let mut tr = Trace::start(p);
    tr.wait_until(4600);
    assert!(seen(&tr, Clip::Wash));
    tr.event(
        5000,
        Input {
            flags: INHIBITED,
            ..p
        },
    );
    tr.event(5100, p);
    tr.wait_until(9800);
    assert!(seen(&tr, Clip::Loaf));

    let edge = Input { x: 2., ..p };
    let mut tr = Trace::start(edge);
    tr.wait_until(1000);
    assert!(seen(&tr, Clip::EdgePeek));
    tr.event(
        1050,
        Input {
            flags: INHIBITED,
            ..edge
        },
    );
    tr.event(1100, edge);
    tr.frames.clear();
    tr.wait_until(3200);
    assert!(
        !seen(&tr, Clip::EdgePeek),
        "edge cooldown reset while changing windows"
    );
}

#[test]
fn sleeping_twitch_never_starts_a_periodic_timer() {
    let p = desktop(PLAYFUL);
    let mut tr = Trace::start(p);
    tr.wait_until(26000);
    let twitch = Input { x: p.x + 5., ..p };
    assert!(showing(tr.event(27000, twitch), Clip::Drowse));
    assert!(showing(tr.wait_until(29000), Clip::Sleep));
    assert_eq!(tr.due, None);
    assert!(showing(tr.event(34000, twitch), Clip::Sleep));
    assert_eq!(tr.due, None);
}

#[test]
fn a_response_near_an_edge_does_not_chain_a_second_trick() {
    let edge = Input {
        x: 3.,
        ..desktop(PLAYFUL)
    };
    for (buttons, scroll, expected) in [
        (1, 0., Clip::Paw),
        (4, 0., Clip::Pounce),
        (0, -1., Clip::Roll),
    ] {
        let mut tr = Trace::start(edge);
        tr.event(
            100,
            Input {
                buttons,
                scroll,
                ..edge
            },
        );
        tr.event(160, edge);
        tr.wait_until(3300);
        assert!(seen(&tr, expected) || (buttons == 1 && seen(&tr, Clip::OtherPaw)));
        assert!(!seen(&tr, Clip::EdgePeek));
    }
}

#[test]
fn a_circle_can_start_with_a_gentle_approach_to_a_seated_cat() {
    let p = desktop(PLAYFUL);
    let mut tr = Trace::start(p);
    assert!(showing(tr.wait_until(1150), Clip::Sit));
    for k in 1..=100 {
        let a = std::f64::consts::TAU * k as f64 / 100.;
        tr.event(
            1150 + k * 16,
            Input {
                x: p.x + 40. * a.sin(),
                y: p.y + 40. * (a.cos() - 1.),
                ..p
            },
        );
    }
    assert!(seen(&tr, Clip::ChaseTail));
    assert!(!seen(&tr, Clip::Pet));
}

#[test]
fn a_wheel_while_pressed_cancels_the_click_and_never_rolls() {
    for flags in [0, PLAYFUL] {
        for momentum in [0, inkstep_core::MOMENTUM] {
            let p = desktop(flags);
            let mut tr = Trace::start(p);
            tr.wait_until(1200);
            let press = Input { buttons: 1, ..p };
            tr.event(1210, press);
            let start = tr.frames.len();
            tr.event(
                1230,
                Input {
                    flags: flags | momentum,
                    scroll: 1.,
                    ..press
                },
            );
            tr.event(1270, p);
            tr.wait_until(2000);
            assert!(tr.frames[start..].iter().all(|r| r.1.alpha == 0));
        }
    }
}

#[test]
fn muted_taps_neither_wake_a_sleeper_nor_bypass_drag_and_menu_guards() {
    for flags in [NO_TAP, NO_TAP | PLAYFUL] {
        for buttons in [1, 2, 3, 4] {
            let p = desktop(flags);
            let mut tr = Trace::start(p);
            let press = Input { buttons, ..p };
            tr.event(1000, press);
            let released = tr.event(1050, p);
            if flags & PLAYFUL == 0 && buttons & 2 != 0 {
                assert_eq!(released.alpha, 0);
            } else {
                assert!(showing(released, Clip::Sit));
            }
            tr.event(1200, press);
            assert_eq!(
                tr.event(
                    1220,
                    Input {
                        x: p.x + 20.,
                        ..press
                    }
                )
                .alpha,
                0
            );
            assert_eq!(tr.event(1250, p).alpha, 0);
        }
    }
    let p = desktop(PLAYFUL | NO_TAP);
    let mut tr = Trace::start(p);
    tr.event(25000, Input { buttons: 1, ..p });
    assert!(showing(tr.event(25055, p), Clip::Sleep));
    assert_eq!(tr.due, None);
}

#[test]
fn changing_a_preference_cancels_pending_and_active_reactions() {
    let p = desktop(PLAYFUL);
    let mut tr = Trace::start(p);
    tr.event(1000, Input { scroll: 1., ..p });
    let muted = Input {
        flags: PLAYFUL | NO_ROLL,
        ..p
    };
    assert_eq!(tr.event(1100, muted).next_ms, 0);
    tr.event(1150, p);
    assert_eq!(tr.wait_until(1600).alpha, 0);
    assert!(!seen(&tr, Clip::Roll));

    let mut tr = Trace::start(p);
    tr.event(1000, Input { buttons: 4, ..p });
    assert!(showing(tr.event(1050, p), Clip::Pounce));
    let muted = Input {
        flags: PLAYFUL | NO_TAP,
        ..p
    };
    assert!(!showing(tr.event(1100, muted), Clip::Pounce));
    assert!(!showing(tr.event(1150, p), Clip::Pounce));
}

#[test]
fn only_motion_uses_the_fast_deadline_and_every_quiet_fade_finishes_on_time() {
    for (fade, stop) in [(0, 3150), (FADE_SHORT, 1500), (FADE_LONG, 6000)] {
        let mut idle_updates = None;
        for rate in [0, FAST_90, FAST_120] {
            let p = desktop(fade | rate);
            let mut tr = Trace::start(p);
            assert_eq!(tr.wait_until(stop - 450).alpha, 255);
            assert!((100..=150).contains(&tr.wait_until(stop - 225).alpha));
            assert!(tr.wait_until(stop - 10).alpha < 25);
            let parked = tr.wait_until(stop + 1);
            assert_eq!((parked.alpha, parked.next_ms, tr.due), (0, 0, None));
            assert_eq!(
                *idle_updates.get_or_insert(tr.frames.len()),
                tr.frames.len()
            );
            assert_eq!(tr.event(stop + 400, Input { x: p.x + 12., ..p }).alpha, 0);

            let mut tr = Trace::start(desktop(fade | rate | PLAYFUL));
            assert!(showing(tr.wait_until(25000), Clip::Sleep));
            assert_eq!(tr.due, None);
        }
    }
}
