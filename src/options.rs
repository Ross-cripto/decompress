
use crate::Tab;

/// Options used when performing extraction.
#[derive(Clone, Debug)]
pub struct ExtractOptions {
    pub tab: Tab,
    // ZIP options
    pub zip_preserve_permissions: bool,
    pub zip_overwrite: bool,
    // RAR options
    pub rar_password: Option<String>,
    pub rar_keep_structure: bool,
}
