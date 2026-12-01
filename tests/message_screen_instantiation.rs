mod common;
use common::*;

use incredible::*;
use incredible_elements::{Rectangle, Text};
use rusticon::ui::screens::message::screen as message;
use rusticon::ui::state::State;

#[test]
fn message_screen_builds_a_default_message() {
    init_tests();
    let screen = message::build();

    // A single message panel is registered.
    assert_eq!(screen.elements().len(), 1);

    let panels = screen.elements().cot::<Rectangle<State>>();
    assert_eq!(panels.len(), 1);

    let texts = panels[0].elements().cot::<Text<State>>();
    assert!(
        texts
            .iter()
            .any(|text| text.get_text() == "App Terminated"),
        "message screen should default to an App Terminated message"
    );
}