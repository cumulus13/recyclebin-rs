//! High-level manager for the Windows Recycle Bin.
//!
//! On Windows, the implementation uses the Windows Shell COM API via the
//! `windows` crate.  On other platforms every method returns
//! [`RecycleBinError::UnsupportedPlatform`].

use crate::error::{RecycleBinError, Result};
use crate::item::RecycleBinItem;

// ---------------------------------------------------------------------------
// Public type
// ---------------------------------------------------------------------------

/// The main entry-point for all Recycle Bin operations.
///
/// Create via [`RecycleBinManager::new`].
pub struct RecycleBinManager;

impl RecycleBinManager {
    /// Create a new manager.  This is cheap and infallible.
    pub fn new() -> Self {
        Self
    }
}

impl Default for RecycleBinManager {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// Windows implementation
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use chrono::{Local, TimeZone};
    use windows::{
        core::PCWSTR,
        Win32::UI::Shell::{
            SHEmptyRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND,
        },
    };

    // Enumerate and manage Recycle Bin items via the PowerShell COM bridge.
    // This approach works on every Windows 10+ installation without additional
    // privileges and produces easily testable JSON output.
    // SHEmptyRecycleBinW is called natively for the clean operation.

    use std::process::Command;

    fn ps_escape(s: &str) -> String {
        s.replace('\'', "''")
    }

    /// Run a PowerShell one-liner and capture stdout.
    fn run_ps(script: &str) -> Result<String> {
        let output = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .output()
            .map_err(|e| RecycleBinError::WindowsShell(e.to_string()))?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
            Err(RecycleBinError::WindowsShell(stderr))
        }
    }

    impl RecycleBinManager {
        /// Return all items currently in the Recycle Bin.
        pub fn list(&self) -> Result<Vec<RecycleBinItem>> {
            // PowerShell COM path to the Recycle Bin
            let script = r#"
$shell = New-Object -ComObject Shell.Application
$bin   = $shell.NameSpace(10)   # 10 = ssfBITBUCKET
$items = $bin.Items()
$out   = @()
foreach ($i in $items) {
    $dateStr = if ($i.ExtendedProperty("DateDeleted")) {
        [datetime]::Parse($i.ExtendedProperty("DateDeleted")).ToString("yyyy-MM-dd HH:mm:ss.ffffff")
    } else {
        [datetime]::Now.ToString("yyyy-MM-dd HH:mm:ss.ffffff")
    }
    $size = try { $i.Size } catch { 0 }
    $out += [PSCustomObject]@{
        Name   = $i.Name
        Path   = $i.Path
        Date   = $dateStr
        Size   = $size
    }
}
$out | ConvertTo-Json -Compress
"#;
            let raw = run_ps(script.trim())?;
            let raw = raw.trim();
            if raw.is_empty() || raw == "null" {
                return Ok(vec![]);
            }

            parse_json_items(raw)
        }

        /// Restore the item at the given **0-based** index.
        pub fn restore(&self, items: &[RecycleBinItem], index: usize) -> Result<()> {
            if index >= items.len() {
                return Err(RecycleBinError::IndexOutOfRange {
                    index,
                    count: items.len(),
                });
            }
            let item = &items[index];
            let path = ps_escape(&item.original_path);
            let script = format!(
                r#"
$shell = New-Object -ComObject Shell.Application
$bin   = $shell.NameSpace(10)
foreach ($i in $bin.Items()) {{
    if ($i.Path -eq '{path}') {{
        $i.InvokeVerb("undelete")
        exit 0
    }}
}}
exit 1
"#,
                path = path
            );
            run_ps(script.trim()).map_err(|e| RecycleBinError::RestoreFailed {
                name: item.name.clone(),
                reason: e.to_string(),
            })?;
            Ok(())
        }

        /// Permanently delete the item at the given **0-based** index.
        pub fn delete(&self, items: &[RecycleBinItem], index: usize) -> Result<()> {
            if index >= items.len() {
                return Err(RecycleBinError::IndexOutOfRange {
                    index,
                    count: items.len(),
                });
            }
            let item = &items[index];
            let path = ps_escape(&item.original_path);
            let script = format!(
                r#"
$shell = New-Object -ComObject Shell.Application
$bin   = $shell.NameSpace(10)
foreach ($i in $bin.Items()) {{
    if ($i.Path -eq '{path}') {{
        $i.InvokeVerb("delete")
        exit 0
    }}
}}
exit 1
"#,
                path = path
            );
            run_ps(script.trim()).map_err(|e| RecycleBinError::DeleteFailed {
                name: item.name.clone(),
                reason: e.to_string(),
            })?;
            Ok(())
        }

        /// Empty the entire Recycle Bin (no confirmation dialogs).
        pub fn empty(&self) -> Result<()> {
            // SHEmptyRecycleBin is the simplest reliable API for this
            unsafe {
                SHEmptyRecycleBinW(
                    None,
                    PCWSTR::null(),
                    SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
                )
                .map_err(|e| RecycleBinError::EmptyFailed(e.to_string()))?;
            }
            Ok(())
        }
    }

    // -----------------------------------------------------------------------
    // Minimal JSON parser (no serde dependency)
    // -----------------------------------------------------------------------

    /// Parse the PowerShell ConvertTo-Json output into `RecycleBinItem`s.
    /// PowerShell can return either a single object or an array.
    fn parse_json_items(raw: &str) -> Result<Vec<RecycleBinItem>> {
        // Normalise: always wrap in an array
        let json = if raw.starts_with('[') {
            raw.to_string()
        } else {
            format!("[{}]", raw)
        };

        // Very small hand-rolled parser: split on "},{" boundaries
        let inner = json.trim_start_matches('[').trim_end_matches(']');
        let mut items = Vec::new();

        for obj_raw in split_objects(inner) {
            let name = extract_field(obj_raw, "Name").unwrap_or_default();
            let path = extract_field(obj_raw, "Path").unwrap_or_default();
            let date_str = extract_field(obj_raw, "Date").unwrap_or_default();
            let size_str = extract_field(obj_raw, "Size").unwrap_or("0".to_string());

            let recycle_date =
                chrono::NaiveDateTime::parse_from_str(&date_str, "%Y-%m-%d %H:%M:%S%.6f")
                    .ok()
                    .and_then(|ndt| Local.from_local_datetime(&ndt).single())
                    .unwrap_or_else(Local::now);

            let size = size_str.parse::<u64>().unwrap_or(0);

            items.push(RecycleBinItem {
                name,
                original_path: path,
                recycle_date,
                size,
            });
        }

        Ok(items)
    }

    fn split_objects(s: &str) -> Vec<&str> {
        // Split JSON array contents on "},{"
        let mut parts = Vec::new();
        let mut depth = 0usize;
        let mut start = 0usize;
        let bytes = s.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            match bytes[i] {
                b'{' => depth += 1,
                b'}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        parts.push(&s[start..=i]);
                        // skip comma + possible whitespace
                        i += 1;
                        while i < bytes.len() && (bytes[i] == b',' || bytes[i] == b' ') {
                            i += 1;
                        }
                        start = i;
                        continue;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        if start < s.len() {
            let tail = s[start..].trim();
            if !tail.is_empty() {
                parts.push(tail);
            }
        }
        parts
    }

    fn extract_field(obj: &str, key: &str) -> Option<String> {
        let search = format!("\"{}\":", key);
        let pos = obj.find(&search)?;
        let rest_owned = obj[pos + search.len()..].to_string();
        let rest = rest_owned.trim_start();

        if let Some(inner) = rest.strip_prefix('"') {
            // String value
            let end = find_json_string_end(inner)?;
            Some(unescape_json(&inner[..end]))
        } else {
            // Number or keyword
            let end = rest
                .find([',', '}'])
                .unwrap_or(rest.len());
            Some(rest[..end].trim().to_string())
        }
    }

    fn find_json_string_end(s: &str) -> Option<usize> {
        let mut escaped = false;
        for (i, c) in s.char_indices() {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                return Some(i);
            }
        }
        None
    }

    fn unescape_json(s: &str) -> String {
        s.replace("\\\"", "\"")
            .replace("\\\\", "\\")
            .replace("\\n", "\n")
            .replace("\\r", "\r")
            .replace("\\t", "\t")
    }
}

// ---------------------------------------------------------------------------
// Non-Windows stub
// ---------------------------------------------------------------------------

#[cfg(not(windows))]
impl RecycleBinManager {
    /// Returns an error on non-Windows platforms.
    pub fn list(&self) -> Result<Vec<RecycleBinItem>> {
        Err(RecycleBinError::UnsupportedPlatform)
    }

    /// Returns an error on non-Windows platforms.
    pub fn restore(&self, _items: &[RecycleBinItem], _index: usize) -> Result<()> {
        Err(RecycleBinError::UnsupportedPlatform)
    }

    /// Returns an error on non-Windows platforms.
    pub fn delete(&self, _items: &[RecycleBinItem], _index: usize) -> Result<()> {
        Err(RecycleBinError::UnsupportedPlatform)
    }

    /// Returns an error on non-Windows platforms.
    pub fn empty(&self) -> Result<()> {
        Err(RecycleBinError::UnsupportedPlatform)
    }
}
