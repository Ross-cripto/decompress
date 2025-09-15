use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use crate::options::ExtractOptions;
use crate::extractor::ExtractionSummary;

pub fn extract_rar_with_progress(
    archive: &PathBuf,
    output: &PathBuf,
    progress_current: &Arc<AtomicUsize>,
    progress_total: &Arc<AtomicUsize>,
    options: &ExtractOptions,
) -> Result<ExtractionSummary, String> {
    fs::create_dir_all(output).map_err(|e| format!("Could not create output: {}", e))?;
    let arch_str = archive.to_string_lossy().to_string();

    // counting pass
    {
        let mut open_archive = unrar::Archive::new(&arch_str)
            .open_for_processing()
            .map_err(|e| format!("unrar open error (count): {}", e))?;

        let mut total = 0usize;
        loop {
            match open_archive.read_header() {
                Ok(Some(file_archive)) => {
                    let filename = file_archive.entry().filename.to_string_lossy().to_string();
                    let is_dir = filename.ends_with('/') || filename.ends_with('\\');
                    if !is_dir {
                        total += 1;
                    }
                    match file_archive.read() {
                        Ok((_data, next_open)) => open_archive = next_open,
                        Err(e) => return Err(format!("unrar read error (count): {}", e)),
                    }
                }
                Ok(None) => break,
                Err(e) => return Err(format!("Error reading header RAR (count): {}", e)),
            }
        }
        progress_total.store(total, Ordering::SeqCst);
    }

    // extraction pass
    let mut open_archive = unrar::Archive::new(&arch_str)
        .open_for_processing()
        .map_err(|e| format!("unrar open error: {}", e))?;

    let mut extracted = 0usize;
    loop {
        match open_archive.read_header() {
            Ok(Some(file_archive)) => {
                let raw_name = file_archive.entry().filename.clone();
                let filename = raw_name.to_string_lossy().to_string();

                let rel = crate::sanitize::sanitize_path(&filename);
                if rel.as_os_str().is_empty() {
                    match file_archive.read() {
                        Ok((_data, next_open)) => open_archive = next_open,
                        Err(e) => return Err(format!("unrar read error (sanitize skip): {}", e)),
                    }
                    continue;
                }

                let outpath = if options.rar_keep_structure {
                    output.join(&rel)
                } else {
                    match rel.file_name() {
                        Some(name) => output.join(name),
                        None => output.join(&rel),
                    }
                };

                let is_dir_by_name = filename.ends_with('/') || filename.ends_with('\\');

                if is_dir_by_name {
                    if let Err(e) = fs::create_dir_all(&outpath) {
                        return Err(format!("Could not create dir {:?}: {}", outpath, e));
                    }
                    match file_archive.read() {
                        Ok((_data, next_open)) => open_archive = next_open,
                        Err(e) => return Err(format!("unrar read error (dir): {}", e)),
                    }
                    continue;
                }

                if outpath.exists() && outpath.is_dir() {
                    match file_archive.read() {
                        Ok((_data, next_open)) => {
                            open_archive = next_open;
                            continue;
                        }
                        Err(e) => return Err(format!("unrar read error (existing dir): {}", e)),
                    }
                }

                let (data, next_open) = file_archive
                    .read()
                    .map_err(|e| format!("unrar read error for {}: {}", filename, e))?;

                if let Some(parent) = outpath.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("Could not create parent {:?}: {}", parent, e))?;
                }

                match File::create(&outpath) {
                    Ok(mut f) => {
                        if let Err(e) = f.write_all(&data) {
                            return Err(format!("Error writing {:?}: {}", outpath, e));
                        }
                        extracted += 1;
                        progress_current.fetch_add(1, Ordering::SeqCst);
                    }
                    Err(e) => {
                        if e.kind() == std::io::ErrorKind::IsADirectory {
                            // treat as dir; continue
                        } else {
                            return Err(format!("Could not create file {:?}: {}", outpath, e));
                        }
                    }
                }

                open_archive = next_open;
            }
            Ok(None) => break,
            Err(e) => return Err(format!("Error reading header RAR: {}", e)),
        }
    }

    Ok(ExtractionSummary { files_extracted: extracted })
}
