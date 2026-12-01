mod common;
use common::*;

use std::rc::Rc;

use incredible::*;
use incredible_elements::{Rectangle, Text};
use rusticon::ui::screens::message::screen as message;
use rusticon::ui::state::{AppPhase, State};

fn panel(screen: &Rectangle<State>) -> Rc<Rectangle<State>> {
    screen.elements().cot::<Rectangle<State>>()[0].clone()
}

#[test]
fn message_panel_renders_the_state_message() {
    init_tests();
    let screen = message::build();
    let panel = panel(&screen);
    let mut state = State::default();
    state.flow.phase = AppPhase::Message;
    state.flow.message_text = Some("Boom".to_string());
    state.flow.message_color = 9;

    panel.trigger_on_state(&mut state, &state_event());

    let texts = panel.elements().cot::<Text<State>>();
    assert_eq!(texts[0].get_text(), "Boom");
}

#[test]
fn message_panel_ignores_non_message_phase() {
    init_tests();
    let screen = message::build();
    let panel = panel(&screen);
    let mut state = State::default();
    state.flow.phase = AppPhase::Main;
    state.flow.message_text = Some("Boom".to_string());

    panel.trigger_on_state(&mut state, &state_event());

    // Unchanged default text: the handler returned early.
    let texts = panel.elements().cot::<Text<State>>();
    assert_eq!(texts[0].get_text(), "App Terminated");
}

fn click_in_message(screen: &Rectangle<State>, state: &mut State) {
    screen.status().computed_showed.set(true);
    let b = &screen.container().effective_bounds;
    b.x.set(0);
    b.y.set(0);
    b.width.set(80);
    b.height.set(24);
    screen.trigger_on_mouse(state, &click(0, 0));
}

#[test]
fn message_click_returns_to_splash_and_reimports() {
    init_io(false);
    let screen = message::build();
    let mut state = State::default();
    state.flow.phase = AppPhase::Message;
    state.editor.file_path = "broken.svg".to_string();

    click_in_message(&screen, &mut state);

    assert_eq!(state.flow.phase, AppPhase::Splash);
    assert_eq!(state.editor.file_path, "favicon.svg");
}

#[test]
fn message_click_returns_to_launch_when_configured() {
    init_io(true);
    let screen = message::build();
    let mut state = State::default();
    state.flow.phase = AppPhase::Message;

    click_in_message(&screen, &mut state);

    assert_eq!(state.flow.phase, AppPhase::Launch);
}

#[test]
fn message_screen_visibility_follows_phase() {
    init_tests();
    let screen = message::build();
    let mut state = State::default();

    state.flow.phase = AppPhase::Message;
    screen.trigger_on_state(&mut state, &state_event());
    assert!(screen.status().showed.get());

    state.flow.phase = AppPhase::Main;
    screen.trigger_on_state(&mut state, &state_event());
    assert!(!screen.status().showed.get());
}