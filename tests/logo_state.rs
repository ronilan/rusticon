mod common;
use common::*;

use incredible::*;
use rusticon::ui::shared::logo;
use rusticon::ui::state::{AppPhase, State};

fn loop_event() -> EventLoop {
    EventLoop {
        loop_count: 0,
        rendering: false,
        draw_requested: false,
        timestamp: 0.0,
    }
}

#[test]
fn logo_loop_returns_early_outside_splash() {
    init_tests();
    let logo = logo::build();
    let mut state = State::default();
    state.flow.phase = AppPhase::Main;

    // No animation set; the handler must return before touching it.
    logo.trigger_on_loop(&mut state, &loop_event());
}

#[test]
fn logo_loop_draws_when_animation_has_progress() {
    init_tests();
    let logo = logo::build();

    let mut anim = Animation::new(2000.0, 8.0, 10.0);
    anim.progress = Some(0.5);
    logo.animation(Some(anim));

    let mut state = State::default();
    state.flow.phase = AppPhase::Splash;

    logo.trigger_on_loop(&mut state, &loop_event());
}

#[test]
fn logo_loop_skips_draw_without_progress() {
    init_tests();
    let logo = logo::build();

    // Animation present but progress is None → no draw.
    logo.animation(Some(Animation::new(2000.0, 8.0, 10.0)));

    let mut state = State::default();
    state.flow.phase = AppPhase::Splash;

    logo.trigger_on_loop(&mut state, &loop_event());
}