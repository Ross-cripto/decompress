use iced::widget::{button, column, progress_bar, row, scrollable, text};
use iced::{time, Application, Command, Element, Length, Settings, Subscription, Theme};
use iced::{Alignment, window};

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::extractor::{self, ExtractionSummary};
use crate::options::ExtractOptions;
use crate::ui;

#[derive(Debug, Clone)]
pub enum Message {
    NoOp,
    SelectArchive,
    ArchiveChosen(Option<PathBuf>),
    SelectOutput,
    OutputChosen(Option<PathBuf>),
    StartExtract,
    ExtractionResult(Result<ExtractionSummary, String>),
    ProgressTick,
    UiMessage(ui::UiMessage),
}

pub struct AppState {
    // basic
    archive: Option<PathBuf>,
    output: Option<PathBuf>,
    busy: bool,
    status: Option<String>,

    // progreso compartido
    total_progress: Option<Arc<AtomicUsize>>,
    current_progress: Option<Arc<AtomicUsize>>,

    // UI internals (kept in ui module)
    ui_state: ui::UiState,
}

pub fn run() -> iced::Result {
  AppState::run(Settings {
      window: window::Settings {
          size: (860, 560),
          ..window::Settings::default()
      },
      ..Settings::default()
  })
}


impl Application for AppState {
    type Message = Message;
    type Executor = iced::executor::Default;
    type Flags = ();
    type Theme = Theme;

    fn new(_: ()) -> (Self, Command<Message>) {
        (
            Self {
                archive: None,
                output: None,
                busy: false,
                status: Some("Ready. Select a file to start.".into()),
                total_progress: None,
                current_progress: None,
                ui_state: ui::UiState::default(),
            },
            Command::perform(async {}, |_| Message::NoOp),
        )
    }

    fn title(&self) -> String {
        "Iced Extractor".into()
    }

   
    fn theme(&self) -> Theme {
      match self.ui_state.theme {
          crate::ThemeOption::Light => Theme::Light,
          crate::ThemeOption::Dark => Theme::Dark,
      }
  }


    fn subscription(&self) -> Subscription<Message> {
        if self.busy {
            time::every(Duration::from_millis(100)).map(|_| Message::ProgressTick)
        } else {
            Subscription::none()
        }
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::SelectArchive => {
                let file = rfd::FileDialog::new().add_filter("Archives", &["zip", "rar"]).pick_file();
                return Command::perform(async move { file }, Message::ArchiveChosen);
            }
            Message::ArchiveChosen(opt) => {
                if let Some(p) = opt {
                    self.archive = Some(p);
                    self.status = Some("File selected.".into());
                } else {
                    self.status = Some("Selection canceled.".into());
                }
            }
            Message::SelectOutput => {
                let dir = rfd::FileDialog::new().pick_folder();
                return Command::perform(async move { dir }, Message::OutputChosen);
            }
            Message::OutputChosen(opt) => {
                if let Some(p) = opt {
                    self.output = Some(p);
                    self.status = Some("Output folder selected.".into());
                } else {
                    self.status = Some("Output selection canceled.".into());
                }
            }
            Message::StartExtract => {
                if self.busy {
                    return Command::none();
                }

                let archive = match &self.archive {
                    Some(p) => p.clone(),
                    None => {
                        self.status = Some("Select a file first.".into());
                        return Command::none();
                    }
                };
                let output = match &self.output {
                    Some(p) => p.clone(),
                    None => {
                        self.status = Some("Select an output folder first.".into());
                        return Command::none();
                    }
                };

                let total = Arc::new(AtomicUsize::new(0));
                let current = Arc::new(AtomicUsize::new(0));
                self.total_progress = Some(total.clone());
                self.current_progress = Some(current.clone());

                // construir opciones desde el ui_state
                let options = ExtractOptions {
                    tab: self.ui_state.current_tab,
                    zip_preserve_permissions: self.ui_state.zip_preserve_permissions,
                    zip_overwrite: self.ui_state.zip_overwrite,
                    rar_password: if self.ui_state.rar_password.is_empty() { None } else { Some(self.ui_state.rar_password.clone()) },
                    rar_keep_structure: self.ui_state.rar_keep_structure,
                };

                self.busy = true;
                self.status = Some("Starting extraction...".into());

                return Command::perform(
                    extractor::perform_extract(archive, output, current.clone(), total.clone(), options),
                    Message::ExtractionResult,
                );
            }
            Message::ExtractionResult(result) => {
                self.busy = false;
                self.total_progress = None;
                self.current_progress = None;

                match result {
                    Ok(s) => self.status = Some(format!("Done! Files extracted: {}", s.files_extracted)),
                    Err(e) => self.status = Some(format!("Error: {}", e)),
                }
            }
            Message::ProgressTick => {
                if let (Some(cur), Some(total)) = (&self.current_progress, &self.total_progress) {
                    let c = cur.load(Ordering::SeqCst);
                    let t = total.load(Ordering::SeqCst);
                    if t == 0 {
                        self.status = Some(format!("Extracting... processed: {}", c));
                    } else {
                        self.status = Some(format!("Extracting: {}/{} ({:.0}%)", c, t, (c as f32 / t as f32) * 100.0));
                    }
                }
            }
            Message::UiMessage(ui_msg) => {
              // Delegar mensajes de UI a ui_state. UiState::update() muta el estado.
              // No intentamos mapear Option<UiMessage> a Command aquí — no hace falta.
              let _ = self.ui_state.update(ui_msg);
          }
          Message::NoOp => {}
        }

        Command::none()
    }

    fn view(&self) -> Element<Message> {
        // pedazos de UI delegados al módulo ui
        let top_row = ui::header(&self.ui_state);
        let tabs = ui::tabs(&self.ui_state);
        let status_text = text(self.status.clone().unwrap_or_else(|| "Ready".into())).size(16);

        let progress = if self.busy {
            if let (Some(cur), Some(total)) = (&self.current_progress, &self.total_progress) {
                let c = cur.load(Ordering::SeqCst) as f32;
                let t = total.load(Ordering::SeqCst) as f32;
                let fraction = if t > 0.0 { (c / t).min(1.0) } else { 0.0 };
                column![progress_bar(0.0..=1.0, fraction).width(Length::Fill).height(20)]
            } else {
                column![text("Calculating entries...")]
            }
        } else {
            column![]
        };

        let content = column![
            top_row,
            tabs,
            ui::section_content(&self.ui_state),
            ui::controls(),
            progress,
            status_text
        ]
        .spacing(12)
        .padding(16);

        scrollable(content).into()
    }
}
