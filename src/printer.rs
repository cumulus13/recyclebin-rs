//! Terminal output helpers that faithfully reproduce the original Python colour scheme
//! using the `make_colors` crate for true-colour (24-bit) hex terminal output.

use make_colors::{make_colors, make_colors_hex, make_colors_with_attrs};

use crate::item::RecycleBinItem;

/// All print helpers live here. Each method is stateless and takes only what it needs.
pub struct Printer;

impl Printer {
    // -----------------------------------------------------------------------
    // Banner
    // -----------------------------------------------------------------------

    /// Print the ASCII-art application banner.
    pub fn banner() {
        let banner = r#"
     _                                        _           _ _____
    | |__  _   _    ___ _   _ _ __ ___  _   _| |_   _ ___/ |___ /
    | '_ \| | | |  / __| | | | '_ ` _ \| | | | | | | / __| | |_ \
    | |_) | |_| | | (__| |_| | | | | | | |_| | | |_| \__ \ |___) |
    |_.__/ \__, |  \___|\__,_|_| |_| |_|\__,_|_|\__,_|___/_|____/
           |___/
"#;
        println!(
            "{}",
            make_colors_hex(banner, "#00FFFF", None).unwrap_or_else(|_| banner.to_string())
        );
    }

    // -----------------------------------------------------------------------
    // Recycle Bin listing
    // -----------------------------------------------------------------------

    /// Print the "Recycle Bin is empty" message.
    pub fn empty_bin() {
        let recycling = make_colors("♻", "green", None);
        let cross = make_colors("✗", "red", None);
        let label = make_colors_hex("Recycle Bin", "#FFFF00", None)
            .unwrap_or_else(|_| "Recycle Bin".into());
        let msg =
            make_colors_hex("is empty", "#FF00AA", None).unwrap_or_else(|_| "is empty".into());
        println!("{} {} {} {}", recycling, cross, label, msg);
    }

    /// Print the section header for the bin listing.
    pub fn list_header() {
        println!(
            "{}",
            make_colors("Recycle Bin Contents:", "black", Some("cyan"))
        );
    }

    /// Print a single [`RecycleBinItem`] at the given 1-based index.
    pub fn list_item(index: usize, item: &RecycleBinItem) {
        let idx_str = make_colors_hex(&format!("{}.", index), "#FF55FF", None)
            .unwrap_or_else(|_| format!("{}.", index));
        let dt_str = make_colors_hex(&format!("[{}]", item.formatted_date()), "#FFFF00", None)
            .unwrap_or_else(|_| format!("[{}]", item.formatted_date()));
        let name_str =
            make_colors_hex(&item.name, "#00FFFF", None).unwrap_or_else(|_| item.name.clone());
        let path_str = make_colors_hex(&item.original_path, "#AAAAFF", None)
            .unwrap_or_else(|_| item.original_path.clone());

        println!("{} {} {} - {}", idx_str, dt_str, name_str, path_str);
    }

    // -----------------------------------------------------------------------
    // Actions
    // -----------------------------------------------------------------------

    /// Print a success message after an item is restored.
    pub fn restored(name: &str) {
        let label = make_colors("Restored:", "black", Some("yellow"));
        let value = make_colors(name, "white", Some("blue"));
        println!("{} {}", label, value);
    }

    /// Print a success message after an item is permanently deleted.
    pub fn deleted(name: &str) {
        let label = make_colors("Deleted:", "white", Some("red"));
        let value = make_colors_hex(name, "#550000", None).unwrap_or_else(|_| name.to_string());
        // Give it a white foreground on dark-red background to keep it readable
        let value = make_colors(&value, "white", Some("red"));
        println!("{} {}", label, value);
    }

    /// Print the "Recycle Bin cleared" confirmation.
    pub fn cleared() {
        println!(
            "{}",
            make_colors_hex("Recycle Bin cleared.", "#FFFF00", None)
                .unwrap_or_else(|_| "Recycle Bin cleared.".into())
        );
    }

    // -----------------------------------------------------------------------
    // Errors / warnings
    // -----------------------------------------------------------------------

    /// Print a restore-failure message.
    pub fn restore_failed(name: &str, reason: &str) {
        let label = make_colors("Failed to restore", "white", Some("red"));
        let who = make_colors(name, "white", Some("blue"));
        let why = make_colors_hex(reason, "#00FFFF", None).unwrap_or_else(|_| reason.to_string());
        let why = make_colors(&why, "black", Some("cyan"));
        println!("{} {}: {}", label, who, why);
    }

    /// Print a delete-failure message.
    pub fn delete_failed(name: &str, reason: &str) {
        let label = make_colors("Failed to delete", "white", Some("red"));
        let who = make_colors_hex(name, "#FFFF00", None).unwrap_or_else(|_| name.to_string());
        let who = make_colors(&who, "black", Some("yellow"));
        let why = make_colors(reason, "white", Some("blue"));
        println!("{} {}: {}", label, who, why);
    }

    /// Print an empty-Recycle-Bin-failure message.
    pub fn empty_failed(reason: &str) {
        let label = make_colors("Failed to clear Recycle Bin:", "white", Some("red"));
        let why = make_colors(reason, "white", Some("blue"));
        println!("{} {}", label, why);
    }

    /// Print an "invalid selection" message.
    pub fn invalid_selection() {
        println!(
            "{}",
            make_colors("Invalid selection.", "black", Some("yellow"))
        );
    }

    /// Print a "no items found" message.
    pub fn no_items_found() {
        println!(
            "{}",
            make_colors_hex("No items found matching your search.", "#00FFFF", None)
                .unwrap_or_else(|_| "No items found matching your search.".into())
        );
    }

    /// Print a generic error.
    pub fn error(msg: &str) {
        let label = make_colors("ERROR:", "white", Some("red"));
        println!("{} {}", label, msg);
    }

    /// Print the winshell-not-found (platform) warning.
    pub fn platform_error() {
        let msg = make_colors("This tool only works on Windows.", "white", Some("red"));
        let hint = make_colors("Please run on a Windows system.", "white", Some("blue"));
        println!("{}", msg);
        println!("{}", hint);
    }

    // -----------------------------------------------------------------------
    // Interactive prompt
    // -----------------------------------------------------------------------

    /// Print the interactive-mode command legend (no trailing newline so the
    /// caller can immediately read user input on the same line).
    pub fn interactive_prompt() {
        let parts: &[(&str, &str)] = &[
            ("please select number", "#00FFFF"),
            ("[n]r = to restore number", "#AA55FF"),
            ("[n1-nX]r to restore number n1 to nX", "#5555FF"),
            ("n1,n2,n3..r = to restore number n1,n2,n3,...", "#5500FF"),
            ("[n]d = to delete number", "#FF00FF"),
            ("[n1-nX]d to delete number n1 to nX", "#FF55FF"),
            ("n1,n2,n3..d = to delete number n1,n2,n3,...", "#FF5500"),
            ("[c] = clean/clear recycle bin", "#FFFF00"),
            ("[q]uit/e[x]it = exit/quit", "#FF0000"),
            (
                "or just type any to search/filter what you want:",
                "#00FFFF",
            ),
        ];

        let mut pieces = Vec::with_capacity(parts.len());
        for (text, hex) in parts {
            let s = make_colors_hex(text, hex, None).unwrap_or_else(|_| (*text).to_string());
            let s = make_colors_with_attrs(&s, "white", None, &["bold"]);
            pieces.push(s);
        }

        print!("{} ", pieces.join(", "));
    }

    /// Print a search result item (subset of a full listing).
    pub fn search_result(index: usize, item: &RecycleBinItem) {
        Self::list_item(index, item);
    }
}
