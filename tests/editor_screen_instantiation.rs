mod common;
use common::*;

use incredible::*;
use incredible_elements::{Button, Text};
use rusticon::ui::screens::editor::screen as editor;
use rusticon::ui::state::State;

#[test]
fn editor_screen_builds_its_canvases_pickers_and_controls() {
    init_tests();
    let screen = editor::build();

    // Two canvases, five color pickers, four color labels/swatches,
    // two size labels, and three size/action buttons.
    assert_eq!(screen.elements().len(), 17);

    let buttons = screen.elements().cot::<Button<State>>();
    for label in ["8x8", "16x16", "Save", "Exit"] {
        assert!(
            buttons.iter().any(|button| button.get_text() == label),
            "editor screen should have a {label:?} button"
        );
    }

    let texts = screen.elements().cot::<Text<State>>();
    assert!(texts.iter().any(|text| text.get_text() == "New:"));
    assert!(texts.iter().any(|text| text.get_text() == "End:"));
}