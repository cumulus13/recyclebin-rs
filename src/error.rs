//! Error types for the recyclebin library.

use thiserror::Error;

/// All errors that can occur when managing the Windows Recycle Bin.
#[derive(Debug, Error)]
pub enum RecycleBinError {
    /// The current platform is not Windows.
    #[error("This tool only works on Windows")]
    UnsupportedPlatform,

    /// A Windows Shell COM/API call failed.
    #[error("Windows Shell error: {0}")]
    WindowsShell(String),

    /// The specified item index was out of range.
    #[error("Index {index} is out of range (Recycle Bin contains {count} items)")]
    IndexOutOfRange { index: usize, count: usize },

    /// Failed to restore an item.
    #[error("Failed to restore '{name}': {reason}")]
    RestoreFailed { name: String, reason: String },

    /// Failed to delete an item.
    #[error("Failed to delete '{name}': {reason}")]
    DeleteFailed { name: String, reason: String },

    /// Failed to empty the Recycle Bin.
    #[error("Failed to empty Recycle Bin: {0}")]
    EmptyFailed(String),

    /// Generic I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Convenient Result alias for this crate.
pub type Result<T> = std::result::Result<T, RecycleBinError>;
