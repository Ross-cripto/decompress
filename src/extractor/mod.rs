use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

use crate::options::ExtractOptions;

pub mod zip;
pub mod rar;

#[derive(Debug, Clone)]
pub struct ExtractionSummary {
    pub files_extracted: usize,
}

pub async fn perform_extract(
    archive: PathBuf,
    output: PathBuf,
    progress_current: Arc<AtomicUsize>,
    progress_total: Arc<AtomicUsize>,
    options: ExtractOptions,
) -> Result<ExtractionSummary, String> {
    let (tx, rx) = futures::channel::oneshot::channel::<Result<ExtractionSummary, String>>();

    std::thread::spawn(move || {
        let res = match options.tab {
            crate::Tab::Zip => zip::extract_zip_with_progress(&archive, &output, &progress_current, &progress_total, &options).map_err(|e| e.to_string()),
            crate::Tab::Rar => rar::extract_rar_with_progress(&archive, &output, &progress_current, &progress_total, &options),
        };
        let _ = tx.send(res);
    });

    match rx.await {
        Ok(r) => r,
        Err(_) => Err("Extraction task cancelled".into()),
    }
}
