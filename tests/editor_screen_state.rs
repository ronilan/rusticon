mod common;
use common::*;

use std::rc::Rc;

use incredible::*;
use incredible_elements::Button;
use rusticon::ui::screens::editor::screen as editor;
use rusticon::ui::state::{AppPhase, State};

fn screen() -> incredible_elements::Rectangle<State> {
    init_tests();
    editor::build()
}

fn button(screen: &incredible_elements::Rectangle<State>, label: &str) -> Rc<Button<State>> {
    screen
        .elements()
        .dcot::<Button<State>>()
        .into_iter()
        .find(|button| button.get_text() == label)
        .unwrap_or_else(|| panic!("the editor should have a {label:?} button"))
}

fn click(screen: &incredible_elements::Rectangle<State>, state: &mut State, label: &str) {
    let button = button(screen, label);
    let pointer = |mouse| EventMouse {
        loop_count: 0,
        mouse,
        modifiers: vec![],
        x: button.get_x(),
        y: button.get_y(),
        timestamp: 0.0,
        source: PointerSource::Mouse,
        click_count: 1,
    };

    // The framework synthesizes `Click` on release after a press over the
    // same element. The screen is never flattened in a unit test, so mark the
    // button visible and give it the cached bounds flattening would set.
    button.status().computed_showed.set(true);
    button
        .container()
        .effective_bounds
        .set(&Bounds::new(
            button.get_x(),
            button.get_y(),
            button.get_width(),
            button.get_height(),
        ));
    button.trigger_on_mouse(state, &pointer(Mouse::Down));
    button.trigger_on_mouse(state, &pointer(Mouse::Up));
}

fn move_event() -> EventMouse {
    EventMouse {
        loop_count: 0,
        mouse: Mouse::Move,
        modifiers: vec![],
        x: 0,
        y: 0,
        timestamp: 0.0,
        source: PointerSource::Mouse,
        click_count: 0,
    }
}

// The framework tracks "a hovered element was found this loop" in a
// process-global flag that is never reset in unit tests. The move-over case
// depends on that flag being false, so it must run before any click in this
// binary. Keep all mouse interactions that set the flag in this one test, with
// the move-over assertion first, to stay deterministic under parallel runs.
#[test]
fn editor_mouse_handlers() {
    let screen = screen();

    // 1. A move over the (hovered) wrapper clears picker mode.
    let mut move_state = State::default();
    move_state.editor.picker_mode = true;
    let b = &screen.container().effective_bounds;
    b.x.set(0);
    b.y.set(0);
    b.width.set(80);
    b.height.set(24);
    screen.status().computed_showed.set(true);
    screen.trigger_on_mouse(&mut move_state, &move_event());
    assert_eq!(move_state.editor.picker_mode, false);

    // 2. The 8x8 button switches to the 8x8 canvas.
    let mut state = State::default();
    click(&screen, &mut state, "8x8");
    assert_eq!(state.editor.size, 8);
    assert_eq!(state.editor.canvas8_data.len(), 64);

    // 3. The 16x16 button switches to the 16x16 canvas.
    let mut state = State::default();
    click(&screen, &mut state, "16x16");
    assert_eq!(state.editor.size, 16);
    assert_eq!(state.editor.canvas16_data.len(), 256);
}

#[test]
fn mouse_move_without_hover_keeps_picker_mode() {
    let screen = screen();
    let mut state = State::default();
    state.editor.picker_mode = true;

    // Shown so it passes attention, but no bounds → mouse not over element →
    // the on_mouse handler is not invoked.
    screen.status().computed_showed.set(true);
    screen.trigger_on_mouse(&mut state, &move_event());

    assert_eq!(state.editor.picker_mode, true);
}

#[test]
fn screen_showed_when_main_phase() {
    let screen = screen();
    let mut state = State::default();
    state.flow.phase = AppPhase::Main;

    screen.trigger_on_state(&mut state, &state_event());

    assert!(screen.status().showed.get());
}

#[test]
fn screen_hidden_when_not_main_phase() {
    let screen = screen();
    let mut state = State::default();
    state.flow.phase = AppPhase::Launch;

    screen.trigger_on_state(&mut state, &state_event());

    assert!(!screen.status().showed.get());
}