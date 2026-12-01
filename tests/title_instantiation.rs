mod common;
use common::*;

use incredible::*;
use rusticon::ui::state::{AppPhase, State};
use rusticon::ui::title_bar;

#[test]
fn title_bar_renders_the_app_name_once_visible() {
    init_tests();
    let title = title_bar::build();
    let mut state = State::default();
    state.flow.phase = AppPhase::Main;
    state.editor.file_path = "favicon.svg".to_string();

    title.trigger_on_state(&mut state, &state_event());

    assert!(
        title.get_text().contains("Rusticon:"),
        "title bar should render the Rusticon header, got {:?}",
        title.get_text()
    );
    assert!(title.get_text().contains("favicon.svg"));
}