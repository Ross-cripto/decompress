
use iced::widget::{button, checkbox, column, row, text, text_input};
use iced::{Element, Length};

use crate::app::Message;
use super::{UiMessage, UiState}; 

pub fn tabs(ui: &UiState) -> Element<Message> {
    row![
        button(if ui.current_tab == crate::Tab::Zip { "ZIP ▸" } else { "ZIP" })
            .on_press(Message::UiMessage(UiMessage::SelectTab(crate::Tab::Zip))),
        button(if ui.current_tab == crate::Tab::Rar { "RAR ▸" } else { "RAR" })
            .on_press(Message::UiMessage(UiMessage::SelectTab(crate::Tab::Rar))),
    ]
    .spacing(8)
    .into()
}

/// Render the section content for the active tab (ZIP or RAR)
pub fn section_content(ui: &UiState) -> Element<Message> {
    match ui.current_tab {
        crate::Tab::Zip => {
            column![
                text("ZIP options").size(16),
                row![
                    checkbox(
                        "Preserve permissions",
                        ui.zip_preserve_permissions,
                        |v| Message::UiMessage(UiMessage::ToggleZipPreservePermissions(v))
                    ),
                    checkbox(
                        "Overwrite existing",
                        ui.zip_overwrite,
                        |v| Message::UiMessage(UiMessage::ToggleZipOverwrite(v))
                    ),
                ]
                .spacing(8),
                row![
                    button("List contents").on_press(Message::NoOp),
                    button("Test zip integrity").on_press(Message::NoOp),
                ]
                .spacing(8)
            ]
            .spacing(10)
            .into()
        }
        crate::Tab::Rar => {
            column![
                text("RAR options").size(16),
                row![
                    text_input("Password (optional)", &ui.rar_password)
                        .on_input(|s| Message::UiMessage(UiMessage::SetRarPassword(s)))
                        .width(Length::FillPortion(2)),
                    checkbox(
                        "Keep structure",
                        ui.rar_keep_structure,
                        |v| Message::UiMessage(UiMessage::ToggleRarKeepStructure(v))
                    ),
                ]
                .spacing(8),
                row![
                    button("Repair/Check").on_press(Message::NoOp),
                    button("Attempt extract with password").on_press(Message::NoOp),
                ]
                .spacing(8)
            ]
            .spacing(10)
            .into()
        }
    }
}
