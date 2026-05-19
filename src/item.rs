//! Representation of a single item inside the Windows Recycle Bin.

use chrono::{DateTime, Local};

/// A single entry in the Windows Recycle Bin.
#[derive(Debug, Clone)]
pub struct RecycleBinItem {
    /// The display name of the item (file/folder name).
    pub name: String,
    /// The original full path the item had before it was deleted.
    pub original_path: String,
    /// The date and time the item was moved to the Recycle Bin.
    pub recycle_date: DateTime<Local>,
    /// Size of the item in bytes (directories report 0).
    pub size: u64,
}

impl RecycleBinItem {
    /// Format the recycle date in a human-readable way (`YYYY/MM/DD HH:MM:SS.ffffff`).
    pub fn formatted_date(&self) -> String {
        self.recycle_date
            .format("%Y/%m/%d %H:%M:%S%.6f")
            .to_string()
    }
}
