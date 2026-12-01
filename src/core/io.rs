use crate::core::shared::{ImportOutcome, SaveData};
use incredible_elements_extra::DroppedItem;

pub trait RusticonIo {
    fn initial_file_path(&self) -> String;
    /// Whether the app boots into the `Launch` phase instead of `Splash`.
    fn starts_at_launch(&self) -> bool {
        false
    }
    fn return_to_launch_on_exit(&self) -> bool {
        false
    }
    fn start_import(&self, path: String);
    fn start_import_drop(&self, item: DroppedItem);
    fn take_import_result(&self) -> Option<ImportOutcome>;
    fn report_message(&self, msg: &str, color_code: u8);
    fn perform_save(&self, save: SaveData);
    fn take_pending_handle(&self) -> Option<crate::platform::FileHandle> {
        None
    }
    fn take_pending_file_path(&self) -> Option<String> {
        None
    }
}