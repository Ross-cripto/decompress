// src/types.rs
use std::fmt;

/// Tipos compartidos por todo el crate: Tab y ThemeOption.
/// Se marcan `pub` para que sean accesibles desde `crate::...`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Zip,
    Rar,
}

impl fmt::Display for Tab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tab::Zip => write!(f, "ZIP"),
            Tab::Rar => write!(f, "RAR"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeOption {
    Light,
    Dark,
}

impl ThemeOption {
    pub fn all_options() -> &'static [ThemeOption] {
        &[ThemeOption::Light, ThemeOption::Dark]
    }
}

impl fmt::Display for ThemeOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ThemeOption::Light => write!(f, "Light"),
            ThemeOption::Dark => write!(f, "Dark"),
        }
    }
}
