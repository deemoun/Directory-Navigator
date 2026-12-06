pub(crate) const ABOUT_TITLE: &str = " About Directory Navigator ";
/// Fixed-width terminal logo, kept separate from translated About content.
pub(crate) const ABOUT_LOGO: [&str; 6] = [
    "██████╗ ███╗   ██╗",
    "██╔══██╗████╗  ██║",
    "██║  ██║██╔██╗ ██║",
    "██║  ██║██║╚██╗██║",
    "██████╔╝██║ ╚████║",
    "╚═════╝ ╚═╝  ╚═══╝",
];
pub(crate) const REPOSITORY_URL: &str = "https://github.com/deemoun/Directory-Navigator";
pub(crate) mod prompt_controller;
pub mod recovery;
pub struct Dialog {
    pub title: &'static str,
    pub message: String,
}

impl Dialog {
    pub(crate) fn is_about(&self) -> bool {
        self.title == ABOUT_TITLE
    }
}
pub(crate) fn open_repository(app: &mut crate::app::App) {
    if !app.last_dialog().is_some_and(Dialog::is_about) {
        return;
    }
    if let Err(error) = app.launcher.request_with(
        app.active,
        REPOSITORY_URL.into(),
        crate::launcher::launch_repository,
    ) {
        app.error(error.to_string());
    }
}
use crate::operations::Kind;
use std::path::PathBuf;

pub enum PromptKind {
    Remote(crate::network::controller::Mutation),
    ImportDos,
    Operation(Kind),
    ClearTempDrive(crate::temp_drive::Clear),
    ClearCommandHistory,
    GoTo,
}

pub struct Prompt {
    pub kind: PromptKind,
    pub sources: Vec<PathBuf>,
    pub base: PathBuf,
    pub field: String,
    /// UTF-8 byte position, always on a character boundary.
    pub cursor: usize,
    /// Input, OK, Cancel, Help.
    pub focus: usize,
    /// Shared Copy/Rename-move draft, including native destination receipts.
    pub copy: Option<crate::copy_dialog::Draft>,
}

impl Prompt {
    pub fn paste(&mut self, text: &str) {
        if self.focus == 0 {
            let previous = self.field.clone();
            paste_input(&mut self.field, &mut self.cursor, text);
            if self.field != previous {
                if let Some(copy) = &mut self.copy {
                    copy.picked = None;
                }
            }
        }
    }
    pub fn title(&self) -> &'static str {
        match self.kind {
            PromptKind::Remote(ref m) => m.title(),
            PromptKind::ClearTempDrive(_) => " Clear Temp Drive ",
            PromptKind::Operation(Kind::Copy) => crate::help_text::COPY,
            PromptKind::Operation(Kind::Move) => crate::help_text::MOVE,
            PromptKind::Operation(Kind::Delete) => " Confirm permanent deletion ",
            PromptKind::Operation(Kind::Trash) => " Move to Trash ",
            PromptKind::Operation(Kind::Mkdir) => " Make directory ",
            PromptKind::ClearCommandHistory => " Clear command history ",
            PromptKind::GoTo => " Go to directory ",
            PromptKind::ImportDos => " Import DOS settings ",
        }
    }

    pub fn edit(&mut self, code: crossterm::event::KeyCode) {
        let previous = self.field.clone();
        edit_input(&mut self.field, &mut self.cursor, code);
        if self.field != previous {
            if let Some(copy) = &mut self.copy {
                copy.picked = None;
            }
        }
    }
}

pub fn paste_input(field: &mut String, cursor: &mut usize, text: &str) {
    let clean: String = text
        .chars()
        .filter(|c| !c.is_control())
        .take(4096)
        .collect();
    if field.len() + clean.len() <= 16_384 {
        crate::turbo::widgets::edit_input(
            field,
            cursor,
            crossterm::event::KeyCode::Null,
            Some(&clean),
        );
    }
}

pub fn edit_input(field: &mut String, cursor: &mut usize, code: crossterm::event::KeyCode) {
    crate::turbo::widgets::edit_input(field, cursor, code, None);
}

pub fn prompt_help(app: &mut crate::app::App) {
    let Some(prompt) = app.modals.prompt() else {
        return;
    };
    let message = match prompt.kind {
        PromptKind::ClearCommandHistory => "Clears recalled commands and saved command history. The current prompt is kept. Cancel leaves history unchanged.",
        PromptKind::Remote(_) => crate::network::HELP,
        PromptKind::ClearTempDrive(_) => "Clears every item in Temp Drive, including hidden files and folders. The Temp Drive directory is kept. The confirmation shows whether items go to Trash or are permanently deleted. Cancel leaves everything unchanged.",
        PromptKind::Operation(Kind::Mkdir) => "Enter a directory name or path.\nRelative paths use the active panel directory.\nExisting files and directories are never overwritten.",
        PromptKind::ImportDos => "Choose an original DN.CFG file. A read-only preview shows supported preferences before Apply. DOS paths, commands and desktop windows are not imported.",
        PromptKind::GoTo => "Enter an absolute or relative directory path.\nRelative paths use the active panel directory.",
        PromptKind::Operation(Kind::Delete) => "Permanently deletes the listed files and directories.\nSymbolic links are removed without following targets.\nCancel leaves everything unchanged.",
        PromptKind::Operation(Kind::Trash) => "Moves the listed items to the system Trash.\nRestore items using your desktop file manager.\nLinks themselves are moved; targets are not followed.\nIf Trash is unavailable, the operation stops without\nfalling back to permanent deletion.",
        PromptKind::Operation(Kind::Copy) => crate::help_text::COPY,
        PromptKind::Operation(Kind::Move) => crate::help_text::MOVE,
    };
    app.push_dialog(Dialog {
        title: " Help ",
        message: message.into(),
    });
}

pub fn message_key(app: &mut crate::app::App, code: crossterm::event::KeyCode) {
    use crossterm::event::KeyCode;
    match code {
        KeyCode::Char('u' | 'U') if app.last_dialog().is_some_and(Dialog::is_about) => {
            crate::update_check::open_release(app);
        }
        KeyCode::Char('g' | 'G') if app.last_dialog().is_some_and(Dialog::is_about) => {
            open_repository(app)
        }
        KeyCode::Esc | KeyCode::Enter => {
            app.pop_dialog();
        }
        KeyCode::Up => app.set_message_offset(app.message_offset().saturating_sub(1)),
        KeyCode::Down => app.set_message_offset(app.message_offset().saturating_add(1)),
        KeyCode::PageUp => app.set_message_offset(app.message_offset().saturating_sub(8)),
        KeyCode::PageDown => app.set_message_offset(app.message_offset().saturating_add(8)),
        KeyCode::Home => app.set_message_offset(0),
        KeyCode::End => app.set_message_offset(usize::MAX),
        _ => {}
    }
}

/// File-manager help is also available from the welcome window.
pub fn keyboard_help(app: &mut crate::app::App) {
    if app.panels[app.active].is_remote() {
        app.push_dialog(Dialog {
            title: " Remote pane help ",
            message: crate::network::HELP.into(),
        });
        return;
    }
    if app.panels[app.active].is_archive() {
        app.push_dialog(Dialog {
            title: " Archive pane help ",
            message: crate::archive::HELP.into(),
        });
        return;
    }
    app.push_dialog(Dialog {
        title: " Directory Navigator — Help ",
        message: format!(
            "{}\n\n{}",
            app.config.language.text(if app.config.shortcuts.is_mac() {
                crate::shortcuts::MANAGER_HELP
            } else {
                crate::commands::help::CLASSIC_MANAGER
            }),
            app.config.language.text(crate::session::HELP)
        ),
    });
    if app.config.shortcuts.is_mac() {
        let language = app.config.language;
        if let Some(help) = app.last_dialog_mut() {
            help.message.push('\n');
            help.message.push_str(
                language.text("Options: Import DOS settings previews DN.CFG preferences"),
            );
        }
    }
}

/// Host bridge: the prompt controller can propose effects but cannot touch files.
pub(crate) fn prompt_action(
    app: &mut crate::app::App,
    focus: Option<usize>,
    target: Option<crate::mouse::Target>,
) {
    let Some(prompt) = app.modals.prompt_mut() else {
        return;
    };
    match prompt_controller::apply(prompt, focus, target) {
        prompt_controller::Effect::None => {}
        prompt_controller::Effect::Submit => app.submit_prompt(),
        prompt_controller::Effect::Cancel => app.modals.set_prompt(None),
        prompt_controller::Effect::Help => prompt_help(app),
    }
}
