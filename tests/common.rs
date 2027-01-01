// Shared test utilities. This is the only shared module; import it from a
// test file with `mod common; use common::*;`. Screen-specific helpers
// (`button`, `click`) stay in the file that needs them.

use std::sync::{Arc, Mutex};

use incredible::*;
use incredible_elements_extra::DroppedItem;
use rusticon::core::io::RusticonIo;
use rusticon::core::shared::{ImportOutcome, SaveData};
use rusticon::platform;
use rusticon::ui::state::State;

/// A configurable in-memory IO backend for tests that need
/// `platform::get_io()` to be live. `import_result` is consumed (taken) by the
/// app loop; `pending_path` is delivered once and then cleared.
#[allow(dead_code)] // only some test binaries need a live IO backend
#[derive(Default)]
pub struct MockIo {
    pub starts_at_launch: bool,
    pub return_to_launch_on_exit: bool,
    pub import_result: Mutex<Option<ImportOutcome>>,
    pub pending_path: Mutex<Option<String>>,
}

impl RusticonIo for MockIo {
    fn initial_file_path(&self) -> String {
        "favicon.svg".to_string()
    }

    fn starts_at_launch(&self) -> bool {
        self.starts_at_launch
    }

    fn return_to_launch_on_exit(&self) -> bool {
        self.return_to_launch_on_exit
    }

    fn start_import(&self, _path: String) {}

    fn start_import_drop(&self, _item: DroppedItem) {}

    fn take_import_result(&self) -> Option<ImportOutcome> {
        self.import_result.lock().unwrap().take()
    }

    fn take_pending_file_path(&self) -> Option<String> {
        self.pending_path.lock().unwrap().take()
    }

    fn report_message(&self, _msg: &str, _color_code: u8) {}

    fn perform_save(&self, _save: SaveData) {}
}

/// Installs a fresh `MockIo` as the process-wide IO backend.
#[allow(dead_code)] // only some test binaries need a live IO backend
pub fn init_io(starts_at_launch: bool) {
    platform::set_io(Arc::new(MockIo {
        starts_at_launch,
        ..Default::default()
    }));
}

pub struct MockOutput;

impl PlatformOutput for MockOutput {
    fn output_platform(&self) -> OutputPlatform {
        OutputPlatform::Terminal
    }

    fn is_true_color(&self) -> bool {
        false
    }

    fn size(&self) -> (usize, usize) {
        (80, 24)
    }

    fn draw_blocks(&self, _x: isize, _y: isize, _blocks: &[Vec<Block>]) {}
}

pub fn now() -> f64 {
    0.0
}

/// Pins the platform output and clock so rendering is deterministic.
pub fn init_tests() {
    Platform::set_now(now);
    Platform::set_output_provider(MockOutput);
}

#[allow(dead_code)] // only some test binaries drive state events
pub fn state_event() -> EventState<State> {
    EventState {
        loop_count: 0,
        prev_state: State::default(),
        timestamp: 0.0,
    }
}

#[allow(dead_code)] // only some test binaries build mouse events
pub fn click(x: isize, y: isize) -> EventMouse {
    EventMouse {
        loop_count: 0,
        mouse: Mouse::Click,
        modifiers: vec![],
        x,
        y,
        timestamp: 0.0,
        source: PointerSource::Mouse,
        click_count: 1,
    }
}

#[allow(dead_code)] // only some test binaries drive resize events
pub fn resize(columns: usize, rows: usize) -> EventWindow {
    EventWindow {
        loop_count: 0,
        window: Window::Resize,
        rows,
        columns,
        focus: true,
        timestamp: 0.0,
    }
}