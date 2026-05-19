//! # recyclebin – CLI binary
//!
//! Author  : Hadi Cahyadi <cumulus13@gmail.com>
//! Homepage: https://github.com/cumulus13/recyclebin-rs
//!
//! Usage:
//!   recyclebin               Print help, show bin contents, and optionally clean
//!   recyclebin -l / --list   List Recycle Bin contents
//!   recyclebin -c / --clean  Empty the Recycle Bin
//!   recyclebin -i / --interactive  Launch interactive manager

use std::io::{self, Write};
use std::process;

use clap::{ArgAction, Parser};
use clap_version_flag::colorful_version;
use recyclebin::{parse_indices, Printer, RecycleBinError, RecycleBinManager};

// ---------------------------------------------------------------------------
// CLI definition
// ---------------------------------------------------------------------------

/// Manage the Windows Recycle Bin from the command line.
#[derive(Debug, Parser)]
#[command(
    name = "recyclebin",
    author = "Hadi Cahyadi <cumulus13@gmail.com>",
    version,
    about = "Manage the Windows Recycle Bin",
    long_about = None,
)]
struct Cli {
    /// List contents of the Recycle Bin
    #[arg(short = 'l', long = "list", action = ArgAction::SetTrue)]
    list: bool,

    /// Clean / empty the Recycle Bin
    #[arg(short = 'c', long = "clean", action = ArgAction::SetTrue)]
    clean: bool,

    /// Launch the interactive Recycle Bin manager
    #[arg(short = 'i', long = "interactive", action = ArgAction::SetTrue)]
    interactive: bool,
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

fn main() {
    let os_args: Vec<String> = std::env::args().collect();
    if os_args.len() == 2 && (os_args[1] == "-V" || os_args[1] == "--version") {
        let version = colorful_version!();
        version.print_and_exit();
    }

    Printer::banner();

    let cli = Cli::parse();
    let manager = RecycleBinManager::new();

    if cli.list {
        cmd_list(&manager);
    } else if cli.clean {
        cmd_clean(&manager);
    } else if cli.interactive {
        cmd_interactive(&manager);
    } else {
        // No flags: print help (which exits), mirroring the Python default behaviour.
        use clap::CommandFactory;
        Cli::command().print_help().ok();
        println!();
        // Attempt a silent clean then show current contents
        let _ = manager.empty();
        cmd_list(&manager);
    }
}

// ---------------------------------------------------------------------------
// Sub-commands
// ---------------------------------------------------------------------------

fn cmd_list(manager: &RecycleBinManager) {
    match manager.list() {
        Err(RecycleBinError::UnsupportedPlatform) => {
            Printer::platform_error();
            process::exit(1);
        }
        Err(e) => {
            Printer::error(&e.to_string());
            process::exit(1);
        }
        Ok(items) if items.is_empty() => {
            Printer::empty_bin();
        }
        Ok(items) => {
            Printer::list_header();
            for (i, item) in items.iter().enumerate() {
                Printer::list_item(i + 1, item);
            }
        }
    }
}

fn cmd_clean(manager: &RecycleBinManager) {
    match manager.empty() {
        Ok(()) => Printer::cleared(),
        Err(RecycleBinError::UnsupportedPlatform) => {
            Printer::platform_error();
            process::exit(1);
        }
        Err(e) => {
            Printer::empty_failed(&e.to_string());
            process::exit(1);
        }
    }
}

fn cmd_interactive(manager: &RecycleBinManager) {
    // Initial listing
    let mut items = match manager.list() {
        Err(RecycleBinError::UnsupportedPlatform) => {
            Printer::platform_error();
            process::exit(1);
        }
        Err(e) => {
            Printer::error(&e.to_string());
            process::exit(1);
        }
        Ok(it) if it.is_empty() => {
            Printer::empty_bin();
            return;
        }
        Ok(it) => {
            Printer::list_header();
            for (i, item) in it.iter().enumerate() {
                Printer::list_item(i + 1, item);
            }
            it
        }
    };

    loop {
        // Flush any pending output before the prompt
        println!();
        Printer::interactive_prompt();
        io::stdout().flush().ok();

        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() {
            break;
        }
        let cmd = line.trim().to_lowercase();

        if cmd.is_empty() {
            // Refresh listing
            items = refresh_list(manager);
            if items.is_empty() {
                break;
            }
            continue;
        }

        // Quit
        if matches!(cmd.as_str(), "q" | "x" | "exit" | "quit") {
            process::exit(0);
        }

        // Clear
        if cmd == "c" {
            match manager.empty() {
                Ok(()) => Printer::cleared(),
                Err(e) => Printer::empty_failed(&e.to_string()),
            }
            items = refresh_list(manager);
            if items.is_empty() {
                break;
            }
            continue;
        }

        // Restore / Delete action
        if cmd.ends_with('r') || cmd.ends_with('d') {
            let action = cmd.chars().last().unwrap();
            let num_part = &cmd[..cmd.len() - 1];
            let indices = parse_indices(num_part, items.len());

            if indices.is_empty() {
                Printer::invalid_selection();
                continue;
            }

            // Process in reverse order so that index positions remain stable
            // after each deletion/restore (the manager accepts the full slice
            // and a single 0-based index per call).
            let mut sorted_indices = indices.clone();
            sorted_indices.sort_unstable_by(|a, b| b.cmp(a)); // descending

            for idx in &sorted_indices {
                let name = &items[*idx].name.clone();
                if action == 'r' {
                    match manager.restore(&items, *idx) {
                        Ok(()) => Printer::restored(name),
                        Err(e) => Printer::restore_failed(name, &e.to_string()),
                    }
                } else {
                    match manager.delete(&items, *idx) {
                        Ok(()) => Printer::deleted(name),
                        Err(e) => Printer::delete_failed(name, &e.to_string()),
                    }
                }
            }

            items = refresh_list(manager);
            if items.is_empty() {
                break;
            }
            continue;
        }

        // Search / filter
        {
            let mut found = false;
            for (i, item) in items.iter().enumerate() {
                if item.name.to_lowercase().contains(&cmd) {
                    Printer::search_result(i + 1, item);
                    found = true;
                }
            }
            if !found {
                Printer::no_items_found();
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Re-fetch the Recycle Bin contents, print the list, and return the items.
fn refresh_list(manager: &RecycleBinManager) -> Vec<recyclebin::RecycleBinItem> {
    match manager.list() {
        Ok(it) if it.is_empty() => {
            Printer::empty_bin();
            vec![]
        }
        Ok(it) => {
            Printer::list_header();
            for (i, item) in it.iter().enumerate() {
                Printer::list_item(i + 1, item);
            }
            it
        }
        Err(e) => {
            Printer::error(&e.to_string());
            vec![]
        }
    }
}
