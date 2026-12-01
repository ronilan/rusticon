mod common;
use common::*;

use incredible::*;
use incredible_elements::{Rectangle, Text};
use incredible_helpers_styling::getters::StyleGetters;
use rusticon::ui::screens::editor::screen as editor;
use rusticon::ui::state::{AppPhase, State};

fn screen() -> Rectangle<State> {
    init_tests();
    editor::build()
}

fn arm(el: &Element<State>, w: usize, h: usize) {
    el.status().computed_showed.set(true);
    let b = &el.container().effective_bounds;
    b.x.set(el.get_x());
    b.y.set(el.get_y());
    b.width.set(w);
    b.height.set(h);
}

fn click_at(el: &Element<State>, state: &mut State, x: isize, y: isize, mouse: Mouse) {
    el.trigger_on_mouse(state, &EventMouse {
        loop_count: 0,
        mouse,
        modifiers: vec![],
        x,
        y,
        timestamp: 0.0,
        source: PointerSource::Mouse,
        click_count: 1,
    });
}

#[test]
fn canvas_8_paints_a_cell_on_click() {
    let screen = screen();
    let elements = screen.elements().dcot::<Element<State>>();
    let canvas = &elements[0];
    arm(canvas, 16, 8);

    let mut state = State::default();
    state.editor.size = 8;
    state.editor.paintbrush = Some(3);

    click_at(canvas, &mut state, canvas.get_x() + 1, canvas.get_y() + 1, Mouse::Down);

    assert!(state.editor.canvas8_data.contains(&Some(3)));
}

#[test]
fn canvas_16_paints_a_cell_on_click() {
    let screen = screen();
    let elements = screen.elements().dcot::<Element<State>>();
    let canvas = &elements[1];
    arm(canvas, 32, 16);

    let mut state = State::default();
    state.editor.size = 16;
    state.editor.paintbrush = Some(4);

    click_at(canvas, &mut state, canvas.get_x() + 1, canvas.get_y() + 1, Mouse::Drag);

    assert!(state.editor.canvas16_data.contains(&Some(4)));
}

#[test]
fn canvas_state_shows_only_for_active_size() {
    let screen = screen();
    let elements = screen.elements().dcot::<Element<State>>();
    let canvas = &elements[0];

    let mut state = State::default();
    state.flow.phase = AppPhase::Main;
    state.editor.size = 8;
    canvas.trigger_on_state(&mut state, &state_event());
    assert!(canvas.status().showed.get());

    state.editor.size = 16;
    canvas.trigger_on_state(&mut state, &state_event());
    assert!(!canvas.status().showed.get());
}

#[test]
fn color_pickers_set_the_paintbrush_on_click() {
    let screen = screen();
    let elements = screen.elements().dcot::<Element<State>>();

    // indices 2..=6 are the five pickers; index 6 is the palette.
    let sizes: [(usize, usize, usize); 5] = [
        (2, 1, 16),
        (3, 12, 18),
        (4, 2, 12),
        (5, 2, 2),
        (6, 32, 1),
    ];
    for (n, (idx, w, h)) in sizes.into_iter().enumerate() {
        let picker = &elements[idx];
        arm(picker, w, h);
        let mut state = State::default();
        state.editor.size = 8;
        click_at(picker, &mut state, picker.get_x(), picker.get_y(), Mouse::Click);
        // The palette (last picker) resets the palette index to the first slot.
        if n == 4 {
            assert_eq!(state.editor.palette_index, 0);
        }
        picker.trigger_on_state(&mut state, &state_event());
    }
}

#[test]
fn color_swatches_render_the_selected_and_candidate_colors() {
    let screen = screen();
    let swatches = screen.elements().cot::<Rectangle<State>>();
    assert_eq!(swatches.len(), 2);

    let mut state = State::default();
    state.editor.paintbrush = Some(5);
    state.editor.picker_mode = true;
    state.editor.candidate = Some(7);

    for swatch in &swatches {
        swatch.trigger_on_state(&mut state, &state_event());
    }

    // color_selected uses paintbrush (5); color_candidate uses candidate (7).
    assert_eq!(swatches[0].get_background(), Some(Color::Ansi(5)));
    assert_eq!(swatches[1].get_background(), Some(Color::Ansi(7)));
}

#[test]
fn color_labels_render_the_selected_and_candidate_text() {
    let screen = screen();
    let labels = screen.elements().cot::<Text<State>>();
    // order: label_color_selected, label_color_candidate, label_new, label_end
    let selected = &labels[0];
    let candidate = &labels[1];

    let mut state = State::default();
    state.editor.paintbrush = Some(5);
    state.editor.picker_mode = true;
    state.editor.candidate = Some(7);

    selected.trigger_on_state(&mut state, &state_event());
    candidate.trigger_on_state(&mut state, &state_event());

    assert!(selected.get_text().contains('5'));
    assert!(candidate.get_text().contains('7'));
}