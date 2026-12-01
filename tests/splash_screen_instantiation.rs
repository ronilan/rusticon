mod common;
use common::*;

use incredible::*;
use rusticon::ui::screens::splash::screen as splash;

#[test]
fn splash_screen_builds_logo_tagline_and_footer() {
    init_tests();
    let screen = splash::build();

    // animated logo, tagline, and made-with footer.
    assert_eq!(screen.elements().len(), 3);
}