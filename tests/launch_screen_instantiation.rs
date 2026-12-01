mod common;
use common::*;

use incredible::*;
use incredible_elements::{Button, Text};
use rusticon::ui::screens::launch::screen as launch;
use rusticon::ui::state::State;

#[test]
fn launch_screen_builds_its_controls() {
    init_tests();
    let screen = launch::build();

    // logo, tagline, made-with footer, hint, and start button.
    assert_eq!(screen.elements().len(), 5);

    let texts = screen.elements().cot::<Text<State>>();
    assert!(
        texts
            .iter()
            .any(|text| text.get_text() == "Drag-n-Drop File to Open"),
        "launch screen should show the drag-and-drop hint"
    );

    let buttons = screen.elements().cot::<Button<State>>();
    assert!(
        buttons
            .iter()
            .any(|button| button.get_text() == "New Icon File"),
        "launch screen should offer a New Icon File button"
    );
}