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

#[test]
fn eight_button_switches_to_the_8x8_canvas() {
    let screen = screen();
    let mut state = State::default();

    click(&screen, &mut state, "8x8");

    assert_eq!(state.editor.size, 8);
    assert_eq!(state.editor.canvas8_data.len(), 64);
}

#[test]
fn sixteen_button_switches_to_the_16x16_canvas() {
    let screen = screen();
    let mut state = State::default();

    click(&screen, &mut state, "16x16");

    assert_eq!(state.editor.size, 16);
    assert_eq!(state.editor.canvas16_data.len(), 256);
}

fn move_hovered() -> EventMouse {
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

#[test]
fn mouse_move_over_hovered_wrapper_clears_picker_mode() {
    let screen = screen();
    let mut state = State::default();
    state.editor.picker_mode = true;

    // Give the screen bounds so the move event lands over it (mouse_over),
    // and mark it shown so it satisfies mouse attention (build() hides it).
    let b = &screen.container().effective_bounds;
    b.x.set(0);
    b.y.set(0);
    b.width.set(80);
    b.height.set(24);
    screen.status().computed_showed.set(true);

    screen.trigger_on_mouse(&mut state, &move_hovered());

    assert_eq!(state.editor.picker_mode, false);
}

#[test]
fn mouse_move_without_hover_keeps_picker_mode() {
    let screen = screen();
    let mut state = State::default();
    state.editor.picker_mode = true;

    // Shown so it passes attention, but no bounds → mouse not over element →
    // the on_mouse handler is not invoked.
    screen.status().computed_showed.set(true);
    screen.trigger_on_mouse(&mut state, &move_hovered());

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