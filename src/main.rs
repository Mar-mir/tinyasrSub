#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tinyasrsub::{job, languages, packs, settings, subtitle};

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use iced::alignment::{Horizontal, Vertical};
use iced::widget::{
    button, checkbox, column, container, pick_list, progress_bar, row, scrollable, svg, text,
    text_input, Space,
};
use iced::{Background, Border, Color, Element, Font, Length, Padding, Subscription, Task, Theme};

use job::JobEvent;
use settings::{Settings, Tone};

const BG: Color = Color::from_rgb(0.137, 0.145, 0.157);
const PANEL: Color = Color::from_rgb(0.180, 0.188, 0.204);
const PANEL2: Color = Color::from_rgb(0.220, 0.231, 0.251);
const BORDER: Color = Color::from_rgb(0.290, 0.302, 0.322);
const TEXT: Color = Color::from_rgb(0.949, 0.949, 0.949);
const MUTED: Color = Color::from_rgb(0.655, 0.671, 0.702);
const RED: Color = Color::from_rgb(0.851, 0.137, 0.137);
const RED_DARK: Color = Color::from_rgb(0.725, 0.110, 0.110);
const ORANGE: Color = Color::from_rgb(1.0, 0.647, 0.0);
const GREEN: Color = Color::from_rgb(0.290, 0.780, 0.420);

const OWNER_LINK: &str = "https://github.com/Nassami1?tab=repositories";
const MODEL_LINK: &str = "https://github.com/dkaraush/tinytranslate";

fn main() -> iced::Result {
    iced::application(App::boot, App::update, App::view)
        .title("tinyasrSub")
        .theme(|_: &App| app_theme())
        .subscription(App::subscription)
        .font(include_bytes!(concat!(env!("OUT_DIR"), "/Vazirmatn-Regular.ttf")).as_slice())
        .font(include_bytes!(concat!(env!("OUT_DIR"), "/Vazirmatn-Bold.ttf")).as_slice())
        .default_font(Font::with_name("Vazirmatn"))
        .window(iced::window::Settings {
            size: iced::Size::new(940.0, 720.0),
            min_size: Some(iced::Size::new(760.0, 560.0)),
            icon: iced::window::icon::from_rgba(
                include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba")).to_vec(),
                256,
                256,
            )
            .ok(),
            ..Default::default()
        })
        .centered()
        .run()
}

fn app_theme() -> Theme {
    Theme::custom(
        "tinyasrSub",
        iced::theme::Palette {
            background: BG,
            text: TEXT,
            primary: RED,
            success: GREEN,
            warning: ORANGE,
            danger: RED,
        },
    )
}

#[derive(Debug, Clone, PartialEq)]
struct LangChoice {
    code: String,
    label: String,
}

impl std::fmt::Display for LangChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

#[derive(Debug, Clone, PartialEq)]
struct ColorChoice {
    hex: String,
    label: String,
}

impl std::fmt::Display for ColorChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

#[derive(Debug, Clone)]
struct FileInfo {
    path: PathBuf,
    format_name: String,
    cue_count: usize,
    error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Screen {
    Main,
    Settings,
}

#[derive(Debug, Clone)]
struct Progress {
    file_name: String,
    cue: usize,
    total_cues: usize,
    elapsed_secs: u64,
}

enum DownloadEvent {
    Progress { code: String, done: u64, total: u64 },
    Done { code: String },
    Error { code: String, message: String },
}

struct App {
    screen: Screen,
    settings: Settings,
    files: Vec<FileInfo>,
    status: String,
    results: Vec<String>,
    last_output_dir: Option<PathBuf>,
    busy: bool,
    progress: Option<Progress>,
    cancel: Arc<AtomicBool>,
    job_rx: Option<Receiver<JobEvent>>,
    confirm_overwrite: Vec<PathBuf>,
    search: String,
    downloading: Option<(String, u64, u64)>,
    download_cancel: Arc<AtomicBool>,
    download_rx: Option<Receiver<DownloadEvent>>,
    show_license: bool,
}

#[derive(Debug, Clone)]
enum Message {
    PickFiles,
    FilesPicked(Option<Vec<PathBuf>>),
    FileDropped(PathBuf),
    RemoveFile(usize),
    SourceChanged(LangChoice),
    ToneChanged(Tone),
    ColorChanged(ColorChoice),
    StartTranslate,
    ConfirmOverwrite,
    DismissOverwrite,
    CancelTranslate,
    Tick,
    OpenSettings,
    BackToMain,
    SearchChanged(String),
    DownloadLang(String),
    CancelDownload,
    DeleteLang(String),
    PickOutputFolder,
    OutputFolderPicked(Option<PathBuf>),
    ClearOutputFolder,
    AskOverwriteToggled(bool),
    OpenLink(String),
    OpenOutputFolder,
    ToggleLicense,
}

impl App {
    fn boot() -> (App, Task<Message>) {
        let mut settings = Settings::load();
        // The English to Persian model is embedded in the exe itself.
        if languages::find(&settings.source_language).is_none() {
            settings.source_language = "en".to_string();
        }
        (
            App {
                screen: Screen::Main,
                settings,
                files: Vec::new(),
                status: String::new(),
                results: Vec::new(),
                last_output_dir: None,
                busy: false,
                progress: None,
                cancel: Arc::new(AtomicBool::new(false)),
                job_rx: None,
                confirm_overwrite: Vec::new(),
                search: String::new(),
                downloading: None,
                download_cancel: Arc::new(AtomicBool::new(false)),
                download_rx: None,
                show_license: false,
            },
            Task::none(),
        )
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::time::every(Duration::from_millis(120)).map(|_| Message::Tick),
            iced::event::listen_with(|event, _status, _window| match event {
                iced::Event::Window(iced::window::Event::FileDropped(path)) => {
                    Some(Message::FileDropped(path))
                }
                _ => None,
            }),
        ])
    }

    fn installed_languages(&self) -> Vec<LangChoice> {
        languages::LANGUAGES
            .iter()
            .filter(|l| l.code == "en" || packs::is_installed(l))
            .map(|l| LangChoice {
                code: l.code.to_string(),
                label: format!("{} ({})", l.persian_name, l.native_name),
            })
            .collect()
    }

    fn add_files(&mut self, paths: Vec<PathBuf>) {
        for path in paths {
            if self.files.iter().any(|f| f.path == path) {
                continue;
            }
            let info = match std::fs::read(&path) {
                Ok(data) => match subtitle::parse_bytes(&data) {
                    Ok(parsed) => FileInfo {
                        path,
                        format_name: parsed.format_name,
                        cue_count: parsed.cues.len(),
                        error: None,
                    },
                    Err(e) => FileInfo {
                        path,
                        format_name: String::new(),
                        cue_count: 0,
                        error: Some(e),
                    },
                },
                Err(e) => FileInfo {
                    path,
                    format_name: String::new(),
                    cue_count: 0,
                    error: Some(e.to_string()),
                },
            };
            self.files.push(info);
        }
    }

    fn start_translation(&mut self) {
        let paths: Vec<PathBuf> = self
            .files
            .iter()
            .filter(|f| f.error.is_none())
            .map(|f| f.path.clone())
            .collect();
        if paths.is_empty() || self.busy {
            return;
        }
        self.busy = true;
        self.results.clear();
        self.progress = None;
        self.status = "در حال ترجمه".to_string();
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        let settings = self.settings.clone();
        let (tx, rx): (Sender<JobEvent>, Receiver<JobEvent>) = std::sync::mpsc::channel();
        self.job_rx = Some(rx);
        std::thread::spawn(move || {
            job::run_translation(paths, settings, cancel, tx);
        });
    }

    fn drain_job_events(&mut self) {
        let mut events = Vec::new();
        if let Some(rx) = &self.job_rx {
            while let Ok(event) = rx.try_recv() {
                events.push(event);
            }
        }
        for event in events {
            match event {
                JobEvent::Progress {
                    file_name,
                    cue,
                    total_cues,
                    elapsed_secs,
                    ..
                } => {
                    self.progress = Some(Progress {
                        file_name,
                        cue,
                        total_cues,
                        elapsed_secs,
                    });
                }
                JobEvent::FileDone {
                    output,
                    failed_cues,
                    warnings,
                    ..
                } => {
                    self.last_output_dir = output.parent().map(|p| p.to_path_buf());
                    self.results.push(format!(
                        "تمام شد: {}",
                        output.file_name().unwrap_or_default().to_string_lossy()
                    ));
                    if !failed_cues.is_empty() {
                        self.results.push(format!(
                            "متن اصلی در {} خط نگه داشته شد. شماره خط ها: {}",
                            failed_cues.len(),
                            failed_cues
                                .iter()
                                .take(20)
                                .map(|n| n.to_string())
                                .collect::<Vec<_>>()
                                .join(" ")
                        ));
                    }
                    for w in warnings {
                        self.results.push(w);
                    }
                }
                JobEvent::Done => {
                    self.busy = false;
                    self.progress = None;
                    self.status = "تمام شد".to_string();
                }
                JobEvent::Cancelled => {
                    self.busy = false;
                    self.progress = None;
                    self.status = "ترجمه لغو شد".to_string();
                }
                JobEvent::Error(message) => {
                    self.busy = false;
                    self.progress = None;
                    self.status = message;
                }
            }
        }
    }

    fn drain_download_events(&mut self) {
        let mut events = Vec::new();
        if let Some(rx) = &self.download_rx {
            while let Ok(event) = rx.try_recv() {
                events.push(event);
            }
        }
        for event in events {
            match event {
                DownloadEvent::Progress { code, done, total } => {
                    self.downloading = Some((code, done, total));
                }
                DownloadEvent::Done { code } => {
                    self.downloading = None;
                    if let Some(lang) = languages::find(&code) {
                        self.status = format!("زبان {} نصب شد", lang.persian_name);
                    }
                }
                DownloadEvent::Error { message, .. } => {
                    self.downloading = None;
                    self.status = message;
                }
            }
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::PickFiles => {
                return Task::perform(
                    async {
                        let handles = rfd::AsyncFileDialog::new()
                            .add_filter(
                                "Subtitle",
                                &[
                                    "srt", "ass", "ssa", "vtt", "sbv", "ttml", "dfxp", "smi",
                                    "sami", "sub", "mpl", "mpl2", "lrc", "xml",
                                ],
                            )
                            .pick_files()
                            .await;
                        handles.map(|hs| hs.iter().map(|h| h.path().to_path_buf()).collect())
                    },
                    Message::FilesPicked,
                );
            }
            Message::FilesPicked(Some(paths)) => self.add_files(paths),
            Message::FilesPicked(None) => {}
            Message::FileDropped(path) => self.add_files(vec![path]),
            Message::RemoveFile(index) => {
                if index < self.files.len() {
                    self.files.remove(index);
                }
            }
            Message::SourceChanged(choice) => {
                self.settings.source_language = choice.code;
                self.settings.save();
            }
            Message::ToneChanged(tone) => {
                self.settings.tone = tone;
                self.settings.save();
            }
            Message::ColorChanged(choice) => {
                self.settings.subtitle_color = choice.hex;
                self.settings.save();
            }
            Message::StartTranslate => {
                if self.settings.ask_before_overwrite {
                    let existing: Vec<PathBuf> = self
                        .files
                        .iter()
                        .filter(|f| f.error.is_none())
                        .map(|f| job::output_path_for(&f.path, &self.settings))
                        .filter(|p| p.exists())
                        .collect();
                    if !existing.is_empty() {
                        self.confirm_overwrite = existing;
                        return Task::none();
                    }
                }
                self.start_translation();
            }
            Message::ConfirmOverwrite => {
                self.confirm_overwrite.clear();
                self.start_translation();
            }
            Message::DismissOverwrite => {
                self.confirm_overwrite.clear();
            }
            Message::CancelTranslate => {
                self.cancel.store(true, Ordering::Relaxed);
            }
            Message::Tick => {
                self.drain_job_events();
                self.drain_download_events();
            }
            Message::OpenSettings => self.screen = Screen::Settings,
            Message::BackToMain => self.screen = Screen::Main,
            Message::SearchChanged(value) => self.search = value,
            Message::DownloadLang(code) => {
                if self.downloading.is_some() {
                    return Task::none();
                }
                let Some(lang) = languages::find(&code) else {
                    return Task::none();
                };
                self.downloading = Some((code.clone(), 0, lang.download_size()));
                self.download_cancel = Arc::new(AtomicBool::new(false));
                let cancel = self.download_cancel.clone();
                let (tx, rx) = std::sync::mpsc::channel::<DownloadEvent>();
                self.download_rx = Some(rx);
                let lang_code = code.clone();
                std::thread::spawn(move || {
                    let Some(lang) = languages::find(&lang_code) else {
                        return;
                    };
                    let progress_tx = tx.clone();
                    let result = packs::download_language(lang, &cancel, |p| {
                        let _ = progress_tx.send(DownloadEvent::Progress {
                            code: lang_code.clone(),
                            done: p.done_bytes,
                            total: p.total_bytes,
                        });
                    });
                    // Validate by loading the translator for this language.
                    let result = result.and_then(|_| {
                        tinyasrsub::engine::Engine::load(&lang_code).map(|_| ())
                    });
                    match result {
                        Ok(()) => {
                            let _ = tx.send(DownloadEvent::Done { code: lang_code });
                        }
                        Err(message) => {
                            let _ = tx.send(DownloadEvent::Error {
                                code: lang_code,
                                message,
                            });
                        }
                    }
                });
            }
            Message::CancelDownload => {
                self.download_cancel.store(true, Ordering::Relaxed);
            }
            Message::DeleteLang(code) => {
                if let Some(lang) = languages::find(&code) {
                    match packs::delete_language(lang) {
                        Ok(()) => {
                            self.status = format!("زبان {} حذف شد", lang.persian_name);
                            if self.settings.source_language == code {
                                self.settings.source_language = "en".to_string();
                                self.settings.save();
                            }
                        }
                        Err(e) => self.status = e,
                    }
                }
            }
            Message::PickOutputFolder => {
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .pick_folder()
                            .await
                            .map(|h| h.path().to_path_buf())
                    },
                    Message::OutputFolderPicked,
                );
            }
            Message::OutputFolderPicked(Some(path)) => {
                self.settings.output_folder = path.to_string_lossy().to_string();
                self.settings.save();
            }
            Message::OutputFolderPicked(None) => {}
            Message::ClearOutputFolder => {
                self.settings.output_folder.clear();
                self.settings.save();
            }
            Message::AskOverwriteToggled(value) => {
                self.settings.ask_before_overwrite = value;
                self.settings.save();
            }
            Message::OpenLink(url) => open_external(&url),
            Message::OpenOutputFolder => {
                if let Some(dir) = &self.last_output_dir {
                    open_external(&dir.to_string_lossy());
                }
            }
            Message::ToggleLicense => self.show_license = !self.show_license,
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let content = match self.screen {
            Screen::Main => self.view_main(),
            Screen::Settings => self.view_settings(),
        };
        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(Background::Color(BG)),
                text_color: Some(TEXT),
                ..Default::default()
            })
            .into()
    }
}

fn open_external(target: &str) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", target])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(target).spawn();
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(target).spawn();
    }
}

// ---------- view helpers ----------

fn fa<'a>(value: impl Into<String>, size: f32, color: Color) -> Element<'a, Message> {
    text(value.into())
        .size(size)
        .color(color)
        .shaping(text::Shaping::Advanced)
        .align_x(Horizontal::Right)
        .width(Length::Fill)
        .into()
}

fn fa_center<'a>(value: impl Into<String>, size: f32, color: Color) -> Element<'a, Message> {
    text(value.into())
        .size(size)
        .color(color)
        .shaping(text::Shaping::Advanced)
        .align_x(Horizontal::Center)
        .width(Length::Fill)
        .into()
}

fn icon<'a>(bytes: &'static [u8], color: Color) -> Element<'a, Message> {
    svg(svg::Handle::from_memory(bytes))
        .width(18)
        .height(18)
        .style(move |_, _| svg::Style { color: Some(color) })
        .into()
}

fn red_button<'a>(
    label: &str,
    icon_bytes: &'static [u8],
    message: Option<Message>,
) -> Element<'a, Message> {
    button(
        row![text(label.to_string()).size(16).color(Color::WHITE), icon(icon_bytes, Color::WHITE)]
            .spacing(8)
            .align_y(Vertical::Center),
    )
    .padding(Padding::from([10, 18]))
    .style(|_, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered | button::Status::Pressed => RED_DARK,
            button::Status::Disabled => Color::from_rgb(0.35, 0.20, 0.20),
            _ => RED,
        })),
        text_color: Color::WHITE,
        border: Border {
            radius: 10.0.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .on_press_maybe(message)
    .into()
}

fn gray_button<'a>(
    label: &str,
    icon_bytes: &'static [u8],
    message: Option<Message>,
) -> Element<'a, Message> {
    button(
        row![text(label.to_string()).size(15).color(TEXT), icon(icon_bytes, TEXT)]
            .spacing(8)
            .align_y(Vertical::Center),
    )
    .padding(Padding::from([9, 16]))
    .style(|_, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered | button::Status::Pressed => PANEL2,
            _ => PANEL,
        })),
        text_color: TEXT,
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    })
    .on_press_maybe(message)
    .into()
}

fn panel<'a>(content: Element<'a, Message>) -> Element<'a, Message> {
    container(content)
        .width(Length::Fill)
        .padding(16)
        .style(|_| container::Style {
            background: Some(Background::Color(PANEL)),
            border: Border {
                color: BORDER,
                width: 1.0,
                radius: 12.0.into(),
            },
            text_color: Some(TEXT),
            ..Default::default()
        })
        .into()
}

const ICON_SETTINGS: &[u8] = include_bytes!("../assets/icons/settings.svg");
const ICON_FILE_UP: &[u8] = include_bytes!("../assets/icons/file-up.svg");
const ICON_LANGUAGES: &[u8] = include_bytes!("../assets/icons/languages.svg");
const ICON_DOWNLOAD: &[u8] = include_bytes!("../assets/icons/download.svg");
const ICON_TRASH: &[u8] = include_bytes!("../assets/icons/trash.svg");
const ICON_FOLDER: &[u8] = include_bytes!("../assets/icons/folder-open.svg");
const ICON_X: &[u8] = include_bytes!("../assets/icons/x.svg");
const ICON_CHECK: &[u8] = include_bytes!("../assets/icons/check.svg");
const ICON_INFO: &[u8] = include_bytes!("../assets/icons/info.svg");
const ICON_EXTERNAL: &[u8] = include_bytes!("../assets/icons/external-link.svg");
const ICON_FILE: &[u8] = include_bytes!("../assets/icons/file-text.svg");
const ICON_GLOBE: &[u8] = include_bytes!("../assets/icons/globe.svg");

impl App {
    fn view_main(&self) -> Element<'_, Message> {
        let header = row![
            gray_button("تنظیمات", ICON_SETTINGS, Some(Message::OpenSettings)),
            Space::new().width(Length::Fill),
            column![
                text("tinyasrSub").size(26).color(TEXT).align_x(Horizontal::Right),
                fa("ترجمه زیرنویس به فارسی روی همین کامپیوتر", 14.0, MUTED),
            ]
            .spacing(2)
            .align_x(Horizontal::Right),
        ]
        .align_y(Vertical::Center);

        let drop_area = container(
            column![
                fa_center("فایل زیرنویس را اینجا رها کنید", 17.0, TEXT),
                fa_center("SRT و ASS و VTT و فرمت های قدیمی پشتیبانی می شوند", 13.0, MUTED),
                container(gray_button(
                    "انتخاب فایل",
                    ICON_FILE_UP,
                    Some(Message::PickFiles),
                ))
                .width(Length::Fill)
                .align_x(Horizontal::Center),
            ]
            .spacing(10),
        )
        .width(Length::Fill)
        .padding(24)
        .style(|_| container::Style {
            background: Some(Background::Color(PANEL)),
            border: Border {
                color: BORDER,
                width: 1.0,
                radius: 14.0.into(),
            },
            text_color: Some(TEXT),
            ..Default::default()
        });

        let mut file_rows: Vec<Element<'_, Message>> = Vec::new();
        for (index, file) in self.files.iter().enumerate() {
            let name = file
                .path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let detail = match &file.error {
                Some(e) => e.clone(),
                None => format!("{} - {} خط", file.format_name, file.cue_count),
            };
            let detail_color = if file.error.is_some() { RED } else { MUTED };
            file_rows.push(panel(
                row![
                    gray_button("حذف", ICON_X, Some(Message::RemoveFile(index))),
                    Space::new().width(Length::Fill),
                    column![fa(name, 15.0, TEXT), fa(detail, 13.0, detail_color)]
                        .spacing(2)
                        .align_x(Horizontal::Right),
                    icon(ICON_FILE, ORANGE),
                ]
                .spacing(10)
                .align_y(Vertical::Center)
                .into(),
            ));
        }

        let installed = self.installed_languages();
        let selected_source = installed
            .iter()
            .find(|l| l.code == self.settings.source_language)
            .cloned()
            .or_else(|| installed.first().cloned());

        let selectors = panel(
            row![
                column![
                    fa("لحن ترجمه", 13.0, MUTED),
                    pick_list(Tone::ALL.to_vec(), Some(self.settings.tone), Message::ToneChanged)
                        .width(170),
                ]
                .spacing(6)
                .align_x(Horizontal::Right),
                Space::new().width(Length::Fill),
                column![
                    fa("زبان مقصد", 13.0, MUTED),
                    fa("فارسی", 17.0, ORANGE),
                ]
                .spacing(6)
                .align_x(Horizontal::Right),
                Space::new().width(Length::Fill),
                column![
                    fa("زبان مبدأ", 13.0, MUTED),
                    pick_list(installed, selected_source, Message::SourceChanged).width(220),
                ]
                .spacing(6)
                .align_x(Horizontal::Right),
            ]
            .align_y(Vertical::Center)
            .into(),
        );

        let has_valid = self.files.iter().any(|f| f.error.is_none());
        let translate_button = container(red_button(
            "شروع ترجمه",
            ICON_LANGUAGES,
            if has_valid && !self.busy {
                Some(Message::StartTranslate)
            } else {
                None
            },
        ))
        .width(Length::Fill)
        .align_x(Horizontal::Center);

        let mut body: Vec<Element<'_, Message>> = vec![
            header.into(),
            drop_area.into(),
        ];
        body.extend(file_rows);
        body.push(selectors);
        body.push(translate_button.into());

        if !self.confirm_overwrite.is_empty() {
            let names = self
                .confirm_overwrite
                .iter()
                .map(|p| p.file_name().unwrap_or_default().to_string_lossy().to_string())
                .collect::<Vec<_>>()
                .join(" و ");
            body.push(panel(
                column![
                    fa(format!("فایل خروجی از قبل هست: {names}"), 15.0, ORANGE),
                    fa("روی فایل قبلی نوشته شود؟", 14.0, TEXT),
                    row![
                        gray_button("نه", ICON_X, Some(Message::DismissOverwrite)),
                        Space::new().width(Length::Fill),
                        red_button("بله بنویس", ICON_CHECK, Some(Message::ConfirmOverwrite)),
                    ],
                ]
                .spacing(10)
                .into(),
            ));
        }

        if self.busy {
            let (percent, detail) = match &self.progress {
                Some(p) => {
                    let pct = if p.total_cues > 0 {
                        p.cue as f32 * 100.0 / p.total_cues as f32
                    } else {
                        0.0
                    };
                    (
                        pct,
                        format!(
                            "{} - خط {} از {} - {} ثانیه",
                            p.file_name, p.cue, p.total_cues, p.elapsed_secs
                        ),
                    )
                }
                None => (0.0, "در حال آماده سازی مدل".to_string()),
            };
            body.push(panel(
                column![
                    fa(format!("در حال ترجمه - {percent:.0} درصد"), 15.0, TEXT),
                    progress_bar(0.0..=100.0, percent)
                        .girth(12)
                        .style(|_| progress_bar::Style {
                            background: Background::Color(PANEL2),
                            bar: Background::Color(RED),
                            border: Border {
                                radius: 6.0.into(),
                                ..Default::default()
                            },
                        }),
                    fa(detail, 13.0, MUTED),
                    container(gray_button("لغو", ICON_X, Some(Message::CancelTranslate)))
                        .width(Length::Fill)
                        .align_x(Horizontal::Left),
                ]
                .spacing(10)
                .into(),
            ));
        }

        if !self.status.is_empty() {
            body.push(fa(self.status.clone(), 15.0, TEXT));
        }
        for line in &self.results {
            body.push(fa(line.clone(), 14.0, MUTED));
        }
        if self.last_output_dir.is_some() && !self.busy {
            body.push(
                container(gray_button(
                    "باز کردن پوشه خروجی",
                    ICON_FOLDER,
                    Some(Message::OpenOutputFolder),
                ))
                .width(Length::Fill)
                .align_x(Horizontal::Right)
                .into(),
            );
        }

        scrollable(
            column(body)
                .spacing(14)
                .padding(20)
                .width(Length::Fill),
        )
        .height(Length::Fill)
        .into()
    }

    fn view_settings(&self) -> Element<'_, Message> {
        let header = row![
            gray_button("بازگشت", ICON_X, Some(Message::BackToMain)),
            Space::new().width(Length::Fill),
            text("تنظیمات").size(24).color(TEXT),
        ]
        .align_y(Vertical::Center);

        let colors = vec![
            ColorChoice { hex: "#FFA500".into(), label: "نارنجی".into() },
            ColorChoice { hex: "#FFFFFF".into(), label: "سفید".into() },
            ColorChoice { hex: "#FFFF00".into(), label: "زرد".into() },
            ColorChoice { hex: "".into(), label: "بدون رنگ".into() },
        ];
        let selected_color = colors
            .iter()
            .find(|c| c.hex == self.settings.subtitle_color)
            .cloned()
            .or_else(|| colors.first().cloned());

        let output_label = if self.settings.output_folder.is_empty() {
            "کنار فایل ورودی".to_string()
        } else {
            self.settings.output_folder.clone()
        };

        let general = panel(
            column![
                fa("ترجمه", 17.0, TEXT),
                row![
                    pick_list(Tone::ALL.to_vec(), Some(self.settings.tone), Message::ToneChanged)
                        .width(170),
                    Space::new().width(Length::Fill),
                    fa("لحن پیش فرض", 14.0, MUTED),
                ]
                .align_y(Vertical::Center),
                row![
                    pick_list(colors, selected_color, Message::ColorChanged).width(170),
                    Space::new().width(Length::Fill),
                    fa("رنگ زیرنویس خروجی", 14.0, MUTED),
                ]
                .align_y(Vertical::Center),
                row![
                    gray_button("انتخاب پوشه", ICON_FOLDER, Some(Message::PickOutputFolder)),
                    gray_button("پاک کردن", ICON_X, Some(Message::ClearOutputFolder)),
                    Space::new().width(Length::Fill),
                    column![
                        fa("پوشه خروجی", 14.0, MUTED),
                        fa(output_label, 13.0, TEXT),
                    ]
                    .align_x(Horizontal::Right),
                ]
                .spacing(8)
                .align_y(Vertical::Center),
                row![
                    checkbox(self.settings.ask_before_overwrite)
                        .on_toggle(Message::AskOverwriteToggled),
                    Space::new().width(Length::Fill),
                    fa("قبل از نوشتن روی فایل قبلی بپرس", 14.0, MUTED),
                ]
                .align_y(Vertical::Center),
            ]
            .spacing(14)
            .into(),
        );

        // Language list
        let query = self.search.trim().to_lowercase();
        let mut lang_rows: Vec<Element<'_, Message>> = Vec::new();
        for lang in languages::LANGUAGES {
            if !query.is_empty()
                && !lang.persian_name.contains(&query)
                && !lang.native_name.to_lowercase().contains(&query)
                && !lang.english_name.to_lowercase().contains(&query)
                && !lang.code.contains(&query)
            {
                continue;
            }
            let installed = lang.code == "en" || packs::is_installed(lang);
            let size_mb = lang.download_size() as f64 / 1_048_576.0;
            let action: Element<'_, Message> = if lang.code == "en" {
                fa("همراه برنامه", 13.0, GREEN)
            } else if let Some((code, done, total)) = &self.downloading {
                if code == lang.code {
                    let pct = if *total > 0 {
                        *done as f32 * 100.0 / *total as f32
                    } else {
                        0.0
                    };
                    row![
                        gray_button("لغو", ICON_X, Some(Message::CancelDownload)),
                        text(format!("{pct:.0} درصد")).size(14).color(ORANGE),
                    ]
                    .spacing(8)
                    .align_y(Vertical::Center)
                    .into()
                } else if installed {
                    gray_button("حذف", ICON_TRASH, Some(Message::DeleteLang(lang.code.into())))
                } else {
                    gray_button("دانلود زبان", ICON_DOWNLOAD, None)
                }
            } else if installed {
                gray_button("حذف", ICON_TRASH, Some(Message::DeleteLang(lang.code.into())))
            } else {
                red_button(
                    "دانلود زبان",
                    ICON_DOWNLOAD,
                    Some(Message::DownloadLang(lang.code.into())),
                )
            };
            lang_rows.push(
                row![
                    action,
                    Space::new().width(Length::Fill),
                    column![
                        fa(
                            format!("{} - {}", lang.persian_name, lang.native_name),
                            15.0,
                            TEXT,
                        ),
                        fa(
                            format!("{} - {:.1} مگابایت", lang.english_name, size_mb),
                            12.0,
                            MUTED,
                        ),
                    ]
                    .spacing(1)
                    .align_x(Horizontal::Right),
                    icon(ICON_GLOBE, if installed { GREEN } else { MUTED }),
                ]
                .spacing(10)
                .align_y(Vertical::Center)
                .into(),
            );
        }

        let languages_panel = panel(
            column![
                fa("زبان ها", 17.0, TEXT),
                fa(
                    "زبان تازه را دانلود کنید تا زیرنویس آن زبان به فارسی ترجمه شود. بعد از دانلود اینترنت لازم نیست.",
                    13.0,
                    MUTED,
                ),
                text_input("جستجوی زبان", &self.search)
                    .on_input(Message::SearchChanged)
                    .padding(10)
                    .align_x(Horizontal::Right),
                scrollable(column(lang_rows).spacing(12).padding(4))
                    .height(320),
            ]
            .spacing(12)
            .into(),
        );

        let mut about_items: Vec<Element<'_, Message>> = vec![
            fa("درباره برنامه", 17.0, TEXT),
            fa(
                "ترجمه با مدل tinytranslate ساخته dkaraush انجام می شود. متن زیرنویس به هیچ سروری فرستاده نمی شود.",
                14.0,
                MUTED,
            ),
            fa("مجوز مدل: Apache License 2.0", 14.0, MUTED),
            fa(
                "منبع های مدل و داده: Tencent Hy-MT3 و Qwen3.8 و FineWeb و FineWeb2 و HPLT و Wikipedia و Aya و OpenAssistant",
                12.0,
                MUTED,
            ),
            row![
                gray_button(
                    "متن مجوز",
                    ICON_INFO,
                    Some(Message::ToggleLicense),
                ),
                gray_button(
                    "گیت هاب سازنده",
                    ICON_EXTERNAL,
                    Some(Message::OpenLink(OWNER_LINK.to_string())),
                ),
                gray_button(
                    "صفحه مدل tinytranslate",
                    ICON_EXTERNAL,
                    Some(Message::OpenLink(MODEL_LINK.to_string())),
                ),
                Space::new().width(Length::Fill),
            ]
            .spacing(8)
            .into(),
        ];
        if self.show_license {
            about_items.push(
                scrollable(
                    text(include_str!("../licenses/Apache-2.0.txt"))
                        .size(12)
                        .color(MUTED),
                )
                .height(220)
                .into(),
            );
        }
        let about = panel(column(about_items).spacing(12).into());

        let mut body: Vec<Element<'_, Message>> = vec![header.into(), general, languages_panel, about];
        if !self.status.is_empty() {
            body.push(fa(self.status.clone(), 14.0, ORANGE));
        }

        scrollable(column(body).spacing(14).padding(20).width(Length::Fill))
            .height(Length::Fill)
            .into()
    }
}
