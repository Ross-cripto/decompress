use std::fs::{self, File};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use crate::options::ExtractOptions;
use crate::extractor::ExtractionSummary;

pub fn extract_zip_with_progress(
    archive: &PathBuf,
    output: &PathBuf,
    progress_current: &Arc<AtomicUsize>,
    progress_total: &Arc<AtomicUsize>,
    options: &ExtractOptions,
) -> Result<ExtractionSummary, Box<dyn std::error::Error + Send + Sync>> {
    let file = File::open(archive)?;
    let mut archive = zip::ZipArchive::new(file)?;

    let mut total = 0usize;
    for i in 0..archive.len() {
        let file_info = archive.by_index(i)?;
        if file_info.name().ends_with('/') {
            continue;
        }
        if let Some(path_inside) = file_info.enclosed_name() {
            let outpath = output.join(path_inside);
            if !options.zip_overwrite && outpath.exists() {
                continue;
            }
        }
        total += 1;
    }
    progress_total.store(total, Ordering::SeqCst);

    let mut extracted = 0usize;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let outpath = match file.enclosed_name() {
            Some(path) => output.join(path),
            None => continue,
        };

        if file.name().ends_with('/') {
            fs::create_dir_all(&outpath)?;
            continue;
        } else {
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent)?;
            }

            if !options.zip_overwrite && outpath.exists() {
                continue;
            }

            let mut outfile = File::create(&outpath)?;
            std::io::copy(&mut file, &mut outfile)?;
            extracted += 1;
            progress_current.fetch_add(1, Ordering::SeqCst);
        }
    }

    Ok(ExtractionSummary { files_extracted: extracted })
}
