mod common;
use common::*;

use std::rc::Rc;

use incredible::*;
use incredible_elements::Button;
use rusticon::ui::screens::editor::screen as editor;
use rusticon::ui::state::State;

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