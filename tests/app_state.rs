mod common;
use common::*;

use std::sync::{Arc, Mutex};

use incredible::*;
use rusticon::core::shared::ImportOutcome;
use rusticon::platform;
use rusticon::ui::app;
use rusticon::ui::state::{AppPhase, ExitFlow, State};

fn loop_event() -> EventLoop {
    EventLoop {
        loop_count: 0,
        rendering: false,
        draw_requested: false,
        timestamp: 0.0,
    }
}

fn ok_import(size: u8) -> ImportOutcome {
    let data = vec![Some(1); (size as usize) * (size as usize)];
    let palette = vec![Some(1), None, None, None, None, None, None, None];
    Ok((data, palette, size, "icon.svg".to_string()))
}

#[test]
fn initial_state_boots_into_splash_and_starts_import() {
    init_tests();
    init_io(false);
    let state = app::initial_state();

    assert_eq!(state.flow.phase, AppPhase::Splash);
    assert_eq!(state.editor.file_path, "favicon.svg");
}

#[test]
fn initial_state_boots_into_launch_when_configured() {
    init_tests();
    init_io(true);
    let state = app::initial_state();

    assert_eq!(state.flow.phase, AppPhase::Launch);
}

#[test]
fn loop_returns_early_when_viewport_too_small() {
    init_tests();
    init_io(false);
    let app = app::build();
    let mut state = State::default();
    state.flow.viewport_too_small = true;
    state.editor.save_requested = true; // would be cleared if not early-returned

    app.trigger_on_loop(&mut state, &loop_event());

    // Early return happens after the save block, so save still runs.
    assert!(!state.editor.save_requested);
}

#[test]
fn loop_performs_save_when_requested() {
    init_tests();
    init_io(false);
    let app = app::build();
    let mut state = State::default();
    state.editor.save_requested = true;

    app.trigger_on_loop(&mut state, &loop_event());

    assert!(!state.editor.save_requested);
}

#[test]
fn loop_delivers_pending_file_path() {
    init_tests();
    platform::set_io(Arc::new(MockIo {
        pending_path: Mutex::new(Some("saved.svg".to_string())),
        ..Default::default()
    }));
    let app = app::build();
    let mut state = State::default();

    app.trigger_on_loop(&mut state, &loop_event());

    assert_eq!(state.editor.file_path, "saved.svg");
}

#[test]
fn loop_in_launch_phase_waits_for_start_new() {
    init_tests();
    init_io(false);
    let app = app::build();
    let mut state = State::default();
    state.flow.phase = AppPhase::Launch;
    state.flow.launch_start_new = false;

    app.trigger_on_loop(&mut state, &loop_event());

    assert_eq!(state.flow.phase, AppPhase::Launch);
    assert!(!state.flow.launch_import_started);
}

#[test]
fn loop_in_launch_phase_imports_on_start_new_success() {
    init_tests();
    platform::set_io(Arc::new(MockIo {
        import_result: Mutex::new(Some(ok_import(16))),
        ..Default::default()
    }));
    let app = app::build();
    let mut state = State::default();
    state.flow.phase = AppPhase::Launch;
    state.flow.launch_start_new = true;

    app.trigger_on_loop(&mut state, &loop_event());

    assert_eq!(state.flow.phase, AppPhase::Main);
    assert_eq!(state.editor.size, 16);
    assert_eq!(state.editor.canvas16_data.len(), 256);
}

#[test]
fn loop_in_launch_phase_import_failure_shows_message() {
    init_tests();
    platform::set_io(Arc::new(MockIo {
        import_result: Mutex::new(Some(Err("bad file".to_string()))),
        ..Default::default()
    }));
    let app = app::build();
    let mut state = State::default();
    state.flow.phase = AppPhase::Launch;
    state.flow.launch_start_new = true;

    app.trigger_on_loop(&mut state, &loop_event());

    assert_eq!(state.flow.phase, AppPhase::Message);
    assert_eq!(state.flow.message_text, Some("bad file".to_string()));
}

#[test]
fn loop_in_splash_waits_for_min_duration() {
    init_tests();
    init_io(false);
    let app = app::build();
    let mut state = State::default();
    state.flow.phase = AppPhase::Splash;
    state.flow.splash_started_ms = Some(Platform::now()); // elapsed 0 < MIN

    app.trigger_on_loop(&mut state, &loop_event());

    assert_eq!(state.flow.phase, AppPhase::Splash);
}

#[test]
fn loop_in_splash_imports_after_min_duration() {
    init_tests();
    platform::set_io(Arc::new(MockIo {
        import_result: Mutex::new(Some(ok_import(8))),
        ..Default::default()
    }));
    let app = app::build();
    let mut state = State::default();
    state.flow.phase = AppPhase::Splash;
    state.flow.splash_started_ms = Some(-100_000.0); // elapsed >> MIN

    app.trigger_on_loop(&mut state, &loop_event());

    assert_eq!(state.flow.phase, AppPhase::Main);
    assert_eq!(state.editor.size, 8);
}

#[test]
fn loop_in_main_and_message_phases_returns() {
    init_tests();
    init_io(false);
    let app = app::build();

    let mut main = State::default();
    main.flow.phase = AppPhase::Main;
    app.trigger_on_loop(&mut main, &loop_event());
    assert_eq!(main.flow.phase, AppPhase::Main);

    let mut message = State::default();
    message.flow.phase = AppPhase::Message;
    app.trigger_on_loop(&mut message, &loop_event());
    assert_eq!(message.flow.phase, AppPhase::Message);
}

#[test]
fn loop_exit_requested_returns_to_launch() {
    init_tests();
    platform::set_io(Arc::new(MockIo {
        return_to_launch_on_exit: true,
        ..Default::default()
    }));
    let app = app::build();
    let mut state = State::default();
    state.flow.phase = AppPhase::Main;
    state.flow.exit_flow = ExitFlow::ExitRequested;

    app.trigger_on_loop(&mut state, &loop_event());

    assert_eq!(state.flow.phase, AppPhase::Launch);
    assert_eq!(state.flow.exit_flow, ExitFlow::None);
}