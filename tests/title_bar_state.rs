mod common;
use common::*;

use incredible::*;
use rusticon::ui::state::{AppPhase, State};
use rusticon::ui::title_bar;

#[test]
fn title_bar_renders_on_resize() {
    init_tests();
    let title = title_bar::build();
    let mut state = State::default();
    state.editor.file_path = "icon.svg".to_string();
    state.editor.size = 16;

    title.trigger_on_window(&mut state, &resize(80, 24));

    let text = title.get_text();
    assert!(text.contains("Rusticon: icon.svg 16x16"), "got {text:?}");
}

#[test]
fn title_bar_shows_only_in_main_phase() {
    init_tests();
    let title = title_bar::build();
    let mut state = State::default();

    state.flow.phase = AppPhase::Main;
    title.trigger_on_state(&mut state, &state_event());
    assert!(title.status().showed.get());
    assert!(title.get_text().contains("Rusticon:"));

    state.flow.phase = AppPhase::Launch;
    title.trigger_on_state(&mut state, &state_event());
    assert!(!title.status().showed.get());
}

#[test]
fn title_bar_hides_when_viewport_too_small() {
    init_tests();
    let title = title_bar::build();
    let mut state = State::default();
    state.flow.phase = AppPhase::Main;
    state.flow.viewport_too_small = true;

    title.trigger_on_state(&mut state, &state_event());

    assert!(!title.status().showed.get());
}