
pub mod tabs;

use iced::widget::{button, column, pick_list, row, text, text_input, checkbox, horizontal_space};
use iced::{Element, Length, Alignment};

use crate::app::Message;
use crate::ThemeOption;

/// Mensajes de UI locales que la `App` convertirá a Message::UiMessage
#[derive(Debug, Clone)]
pub enum UiMessage {
    ThemeSelected(ThemeOption),
    SelectTab(super::Tab),
    ToggleZipPreservePermissions(bool),
    ToggleZipOverwrite(bool),
    SetRarPassword(String),
    ToggleRarKeepStructure(bool),
}

// Estado de la UI (opciones, pestaña activa, etc.)
#[derive(Clone)]
pub struct UiState {
    pub theme: ThemeOption,
    pub current_tab: super::Tab,
    pub zip_preserve_permissions: bool,
    pub zip_overwrite: bool,
    pub rar_password: String,
    pub rar_keep_structure: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            theme: ThemeOption::Light,
            current_tab: super::Tab::Zip,
            zip_preserve_permissions: false,
            zip_overwrite: true,
            rar_password: String::new(),
            rar_keep_structure: true,
        }
    }
}

// update aplica cambios locales de UI; devuelve Option<UiMessage> por compatibilidad
// (la App puede mapearlo a Command si quiere).
impl UiState {
    pub fn update(&mut self, msg: UiMessage) -> Option<UiMessage> {
        match msg {
            UiMessage::ThemeSelected(t) => self.theme = t,
            UiMessage::SelectTab(tab) => self.current_tab = tab,
            UiMessage::ToggleZipPreservePermissions(v) => self.zip_preserve_permissions = v,
            UiMessage::ToggleZipOverwrite(v) => self.zip_overwrite = v,
            UiMessage::SetRarPassword(s) => self.rar_password = s,
            UiMessage::ToggleRarKeepStructure(v) => self.rar_keep_structure = v,
        }
        None
    }
}

// header: título y selector de tema
pub fn header(ui: &UiState) -> Element<Message> {
    let title = text("Iced Extractor").size(36);
    let picker = pick_list(
        ThemeOption::all_options(),
        Some(ui.theme),
        |t| Message::UiMessage(UiMessage::ThemeSelected(t)),
    );

    row![horizontal_space(Length::Fill), title, picker]
        .align_items(Alignment::Center)
        .into()
}

// tabs: delega en ui::tabs
pub fn tabs(ui: &UiState) -> Element<Message> {
    tabs::tabs(ui)
}

// section_content: delega en ui::tabs
pub fn section_content(ui: &UiState) -> Element<Message> {
    tabs::section_content(ui)
}

// controles principales (botones) — se envían mensajes a la App
pub fn controls() -> Element<'static, Message> {
    row![
        button("Select file").on_press(Message::SelectArchive),
        button("Select output folder").on_press(Message::SelectOutput),
        button("Extract!").on_press(Message::StartExtract),
    ]
    .spacing(10)
    .into()
}
