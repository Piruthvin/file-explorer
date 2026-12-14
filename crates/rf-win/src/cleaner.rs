//! Storage Cleaner: scans temporary folders and finds large files safely.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct CleanSummary {
    pub temp_files_count: usize,
    pub temp_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct LargeFileEntry {
    pub path: PathBuf,
    pub bytes: u64,
}

/// Scans the user's `%TEMP%` directory and returns the file count and total size.
pub fn scan_temp() -> CleanSummary {
    let temp_dir = std::env::temp_dir();
    let mut count = 0usize;
    let mut bytes = 0u64;
    if let Ok(entries) = fs::read_dir(&temp_dir) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    count += 1;
                    bytes += meta.len();
                }
            }
        }
    }
    CleanSummary {
        temp_files_count: count,
        temp_bytes: bytes,
    }
}

/// Safely removes files in `%TEMP%` that are not currently locked by running apps.
pub fn clean_temp() -> CleanSummary {
    let temp_dir = std::env::temp_dir();
    let mut removed_count = 0usize;
    let mut freed_bytes = 0u64;
    if let Ok(entries) = fs::read_dir(&temp_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    let len = meta.len();
                    if fs::remove_file(&path).is_ok() {
                        removed_count += 1;
                        freed_bytes += len;
                    }
                }
            }
        }
    }
    CleanSummary {
        temp_files_count: removed_count,
        temp_bytes: freed_bytes,
    }
}

/// Finds files larger than `min_bytes` under `root` (e.g. 100 MB = 100 * 1024 * 1024).
pub fn find_large_files(root: &Path, min_bytes: u64, max_results: usize) -> Vec<LargeFileEntry> {
    let mut results = Vec::new();
    collect_large(root, min_bytes, &mut results);
    results.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    results.truncate(max_results);
    results
}

fn collect_large(dir: &Path, min_bytes: u64, out: &mut Vec<LargeFileEntry>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            collect_large(&path, min_bytes, out);
        } else if meta.is_file() && meta.len() >= min_bytes {
            out.push(LargeFileEntry {
                path,
                bytes: meta.len(),
            });
        }
    }
}
