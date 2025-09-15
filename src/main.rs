mod app;
mod extractor;
mod options;
mod ui;
mod sanitize;
mod types;                 
pub use types::{Tab, ThemeOption};

fn main() -> iced::Result {
    app::run()
}
