mod common;
use common::*;

use incredible::*;
use rusticon::ui::screens::launch::screen as launch;
use rusticon::ui::state::{AppPhase, State};

#[test]
fn launch_screen_shows_only_in_launch_phase() {
    init_tests();
    let screen = launch::build();
    let mut state = State::default();

    state.flow.phase = AppPhase::Launch;
    screen.trigger_on_state(&mut state, &state_event());
    assert!(screen.status().showed.get());

    state.flow.phase = AppPhase::Main;
    screen.trigger_on_state(&mut state, &state_event());
    assert!(!screen.status().showed.get());
}

#[test]
fn launch_screen_hides_when_viewport_too_small() {
    init_tests();
    let screen = launch::build();
    let mut state = State::default();
    state.flow.phase = AppPhase::Launch;
    state.flow.viewport_too_small = true;

    screen.trigger_on_state(&mut state, &state_event());

    assert!(!screen.status().showed.get());
}