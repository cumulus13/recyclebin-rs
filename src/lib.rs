//! # recyclebin
//!
//! A production-ready library and CLI tool to manage the Windows Recycle Bin.
//!
//! ## Author
//! Hadi Cahyadi <cumulus13@gmail.com>
//!
//! ## Homepage
//! <https://github.com/cumulus13/recyclebin-rs>
//!
//! ## Features
//! - List all items currently in the Recycle Bin
//! - Restore individual or batched items by index
//! - Permanently delete individual or batched items by index
//! - Empty the entire Recycle Bin
//! - Search/filter items by name
//! - Rich colorised terminal output via `make_colors`
//!
//! ## Platform
//! This crate is **Windows-only**. The public types and error variants are
//! always compiled, but the Windows implementation is only compiled on
//! `cfg(windows)`.

pub mod error;
pub mod item;
pub mod manager;
pub mod printer;
pub mod selector;

pub use error::RecycleBinError;
pub use item::RecycleBinItem;
pub use manager::RecycleBinManager;
pub use printer::Printer;
pub use selector::parse_indices;
