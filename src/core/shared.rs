use std::sync::{Arc, LazyLock, Mutex};

pub type ImportPayload = (Vec<Option<u8>>, Vec<Option<u8>>, u8, String);
pub type ImportOutcome = Result<ImportPayload, String>;

/// Everything the IO backend needs to persist the current canvas.
///
/// This is a plain data carrier so the platform layer never depends on the
/// UI `State` type (keeping the dependency direction `ui -> core -> platform`).
/// The reusable file handle is only meaningful on the web target, so it is
/// gated to `wasm32` to avoid carrying a dead field on native builds.
pub struct SaveData {
    pub data: Vec<Option<u8>>,
    pub palette: Vec<Option<u8>>,
    pub size: usize,
    pub file_path: String,
    #[cfg(target_arch = "wasm32")]
    pub handle: Option<crate::platform::FileHandle>,
}

impl SaveData {
    pub fn new(
        data: Vec<Option<u8>>,
        palette: Vec<Option<u8>>,
        size: usize,
        file_path: String,
        _handle: Option<crate::platform::FileHandle>,
    ) -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            SaveData {
                data,
                palette,
                size,
                file_path,
                handle: _handle,
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            SaveData {
                data,
                palette,
                size,
                file_path,
            }
        }
    }
}

// Shared between bootstrap orchestration and splash footer.
pub static RESULT_HOLDER: LazyLock<Arc<Mutex<Option<ImportOutcome>>>> =
    LazyLock::new(|| Arc::new(Mutex::new(None)));