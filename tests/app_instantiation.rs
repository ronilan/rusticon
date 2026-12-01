mod common;
use common::*;

use incredible::*;
use rusticon::ui::app;

#[test]
fn app_builds_with_all_screens_and_overlays() {
    init_tests();
    let app = app::build();

    // 4 screens (launch, splash, editor, message) plus the title bar,
    // viewport guard, and file-drop overlay.
    assert_eq!(app.elements().len(), 7);
}