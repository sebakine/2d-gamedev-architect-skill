//! Shared safe filesystem traversal and bounded reading utilities.
//! Blocks symlinks and Windows NTFS directory junctions while tolerating
//! OneDrive Files On-Demand placeholders whose canonical path matches their entry path.

use std::{
    fs::{self, File},
    io::{self, Read},
    path::Path,
};

/// Returns true if `path` is a symlink or a Windows NTFS reparse point
/// redirecting outside its own canonical directory entry (e.g. directory junction).
#[cfg(windows)]
pub fn is_redirected(path: &Path, meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    if meta.file_type().is_symlink() {
        return true;
    }
    if meta.file_attributes() & 0x0400 != 0 {
        let Ok(resolved) = path.canonicalize() else {
            return true;
        };
        let parent_raw = match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => Path::new("."),
        };
        let Ok(parent_canon) = parent_raw.canonicalize() else {
            return true;
        };
        let same_parent = resolved.parent() == Some(parent_canon.as_path());
        let same_name = match (path.file_name(), resolved.file_name()) {
            (Some(a), Some(b)) => a
                .to_string_lossy()
                .eq_ignore_ascii_case(&b.to_string_lossy()),
            // Path has no final file_name component (e.g. "." or root)
            (None, _) => resolved == parent_canon,
            _ => false,
        };
        return !(same_parent && same_name);
    }
    false
}

/// Returns true if `path` is a symlink.
#[cfg(not(windows))]
pub fn is_redirected(_path: &Path, meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}

/// Checks `symlink_metadata` on `path` and returns `Err` if it exists and is redirected.
pub fn reject_redirected(path: &Path, label: &str) -> Result<(), String> {
    if let Ok(meta) = fs::symlink_metadata(path) {
        if is_redirected(path, &meta) {
            return Err(format!("Refusing symlink or junction at {label}"));
        }
    }
    Ok(())
}

/// Reads up to `max_bytes` from `path` using `.take(max_bytes + 1)` to eliminate TOCTOU and OOM.
pub fn read_bounded_bytes(path: &Path, max_bytes: u64, label: &str) -> io::Result<Vec<u8>> {
    let meta = fs::symlink_metadata(path)?;
    if is_redirected(path, &meta) {
        return Err(io::Error::other(format!(
            "Refusing symlink or junction at {label}"
        )));
    }
    if !meta.is_file() {
        return Err(io::Error::other(format!(
            "Expected a regular file at {label}"
        )));
    }
    let file = File::open(path)?;
    let mut buf = Vec::with_capacity(meta.len().min(max_bytes).min(65_536) as usize);
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)?;
    if buf.len() as u64 > max_bytes {
        return Err(io::Error::other(format!(
            "{label} exceeds {max_bytes} byte safety limit"
        )));
    }
    Ok(buf)
}

/// Reads a UTF-8 file strictly up to `max_bytes`.
pub fn read_bounded_string(path: &Path, max_bytes: u64, label: &str) -> io::Result<String> {
    let bytes = read_bounded_bytes(path, max_bytes, label)?;
    String::from_utf8(bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Reads a text file up to `max_bytes`, decoding invalid UTF-8 lossily so non-UTF-8 files never crash scans.
pub fn read_bounded_lossy(path: &Path, max_bytes: u64, label: &str) -> io::Result<String> {
    read_bounded_lossy_flagged(path, max_bytes, label).map(|(text, _)| text)
}

/// Reads a text file up to `max_bytes`, returning `(text, had_invalid_utf8)`.
pub fn read_bounded_lossy_flagged(
    path: &Path,
    max_bytes: u64,
    label: &str,
) -> io::Result<(String, bool)> {
    let bytes = read_bounded_bytes(path, max_bytes, label)?;
    match String::from_utf8(bytes) {
        Ok(text) => Ok((text, false)),
        Err(err) => Ok((String::from_utf8_lossy(err.as_bytes()).into_owned(), true)),
    }
}
