# recyclebin-rs 🗑️

A production-ready Rust **library and CLI tool** for managing the Windows Recycle Bin with full true-colour (24-bit) terminal output.

| | |
|---|---|
| **Author** | Hadi Cahyadi \<cumulus13@gmail.com\> |
| **License** | MIT |
| **Platform** | Windows 10+ |
| **Crate** | `recyclebin` |
| **Binary** | `recyclebin` |

---

## Features

- 📋 List every item in the Recycle Bin (name, original path, deletion date)
- ♻️  Restore items individually, by range (`2-5`), or comma-list (`1,3,7`)
- 🗑️  Permanently delete items by the same selection syntax
- 🧹 Empty the entire Recycle Bin (no confirmation dialog)
- 🔍 Search / filter items by name in interactive mode
- 🎨 Rich hex true-colour output via [`make_colors`](https://crates.io/crates/make_colors)
- 🏗️  Clean `lib` + `bin` separation — embed the manager in your own project

---

## Installation

```bash
cargo install recyclebin
```

Or clone and build:

```bash
git clone https://github.com/cumulus13/recyclebin-rs
cd recyclebin-rs
cargo build --release
```

The binary is placed in `target/release/recyclebin.exe`.

---

## Usage

```
recyclebin [OPTIONS]

Options:
  -l, --list         List contents of the Recycle Bin
  -c, --clean        Empty the Recycle Bin
  -i, --interactive  Launch the interactive manager
  -h, --help         Print help
  -V, --version      Print version
```

### Interactive mode commands

| Input | Action |
|-------|--------|
| `<Enter>` | Refresh the list |
| `Nr` | Restore item #N |
| `N1-N2r` | Restore items N1 through N2 |
| `N1,N2,N3r` | Restore items N1, N2, N3 |
| `Nd` | Permanently delete item #N |
| `N1-N2d` | Delete items N1 through N2 |
| `c` | Empty the entire Recycle Bin |
| `<text>` | Search/filter items by name |
| `q` / `x` / `quit` / `exit` | Quit |

---

## Library usage

```toml
[dependencies]
recyclebin = "0.1"
```

```rust
use recyclebin::{RecycleBinManager, Printer};

fn main() {
    let manager = RecycleBinManager::new();

    let items = manager.list().expect("Failed to list Recycle Bin");
    for (i, item) in items.iter().enumerate() {
        Printer::list_item(i + 1, item);
    }

    // Restore the first item
    if !items.is_empty() {
        manager.restore(&items, 0).expect("Failed to restore");
    }

    // Empty the bin
    manager.empty().expect("Failed to empty");
}
```

---

## Dependencies

| Crate | Purpose |
|-------|---------|
| [`make_colors`](https://crates.io/crates/make_colors) | 24-bit hex/RGB terminal colours |
| [`clap`](https://crates.io/crates/clap) | Argument parsing |
| [`thiserror`](https://crates.io/crates/thiserror) | Ergonomic error types |
| [`chrono`](https://crates.io/crates/chrono) | Date/time formatting |
| [`windows`](https://crates.io/crates/windows) | Windows Shell API (Windows only) |

---

## License

MIT — see [LICENSE](LICENSE) for details.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)