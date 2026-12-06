//! Small owned actions on error messages. No I/O or state changes during painting.
use crate::{app::App, modals::ModalId, mouse::Target};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub(crate) enum Context {
    Deletion { path: PathBuf },
    SettingsSave,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    OpenFolder,
    CopyDetails,
    RetrySaving,
}
pub(crate) fn context(app: &App) -> Option<&Context> {
    let active = app.desktop.target();
    let top = app.modal_top()?;
    if top.focus != crate::focus::Focus::Message || app.modals.top(active) != Some(top) {
        return None;
    }
    app.modals.message_recovery(active)
}
pub(crate) fn error(app: &mut App, message: String, context: Context) {
    app.error(message);
    app.modals
        .set_message_recovery(app.desktop.target(), context);
}
pub(crate) fn controls(
    app: &App,
    rect: crate::presentation::layout::Rect,
    spec: &mut crate::turbo::dialog_spec::DialogSpec<'_>,
) -> bool {
    use crate::turbo::dialog_spec::{Control, ControlKind};
    let Some(context) = context(app) else {
        return false;
    };
    let Some(id) = app.modal_top().map(|m| m.id) else {
        return false;
    };
    let mut buttons = vec![("[ Close ]", Target::CloseDialog, true)];
    match context {
        Context::Deletion { path } => {
            buttons.push((
                "Open containing folder",
                Target::MessageRecovery(id, Action::OpenFolder),
                path.parent().is_some() && !app.panels[app.active].loading,
            ));
            buttons.push((
                "Copy details",
                Target::MessageRecovery(id, Action::CopyDetails),
                true,
            ));
        }
        Context::SettingsSave => buttons.push((
            "Retry saving",
            Target::MessageRecovery(id, Action::RetrySaving),
            true,
        )),
    }
    let labels = buttons
        .iter()
        .map(|b| app.config.language.text(b.0))
        .collect::<Vec<_>>();
    let bounds = crate::dialog_theme::button_row(
        crate::presentation::layout::Rect::new(
            rect.x + 2,
            rect.bottom() - 2,
            rect.width.saturating_sub(4),
            1,
        ),
        &labels,
        12,
        2,
    );
    for (index, ((_, target, enabled), bounds)) in buttons.into_iter().zip(bounds).enumerate() {
        let mut control = Control::new(
            index,
            bounds,
            ControlKind::Button(labels[index].into()),
            target,
        );
        control.enabled = enabled;
        spec.control(control);
    }
    true
}
pub(crate) fn action(app: &mut App, id: ModalId, action: Action) {
    if app.modal_top().is_none_or(|m| m.id != id) {
        return;
    }
    let Some(context) = context(app).cloned() else {
        return;
    };
    match (context, action) {
        (Context::Deletion { .. }, Action::CopyDetails) => {
            if let Some(dialog) = app.last_dialog() {
                crate::clipboard::copy(app, dialog.message.clone());
            }
        }
        (Context::Deletion { path }, Action::OpenFolder) => {
            if app.panels[app.active].loading {
                return;
            }
            let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) else {
                return;
            };
            let directory = parent.to_path_buf();
            let name = path.file_name().map(|n| n.to_os_string());
            app.pop_dialog();
            app.panels[app.active].go_to(directory, app.config.show_hidden);
            app.panels[app.active].focus_after_refresh = name;
            crate::windowing::activate(app, crate::desktop::WindowId::MANAGER);
        }
        (Context::SettingsSave, Action::RetrySaving) => {
            app.pop_dialog();
            // Quit was already cancelled; save through the normal store checks,
            // without reloading preferences or resuming a previous quit review.
            app.save_config();
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retired_message_actions_cannot_save_or_copy_from_a_replacement() -> std::io::Result<()> {
        struct Temp(std::path::PathBuf);
        impl Drop for Temp {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let root = Temp(
            std::env::temp_dir().join(format!("dn-stale-error-action-{}", std::process::id())),
        );
        std::fs::create_dir(&root.0)?;
        let mut app = App::new(root.0.clone())?;
        app.config_store = crate::config::Store::new(Some(root.0.join("config.conf")));
        error(&mut app, "old".into(), Context::SettingsSave);
        let old = app.modal_top().unwrap().id;
        app.pop_dialog();
        error(
            &mut app,
            "replacement".into(),
            Context::Deletion {
                path: std::env::temp_dir().join("not-a-real-action"),
            },
        );
        let current = app.modal_top().unwrap().id;
        app.editor_clipboard = "kept".into();
        action(&mut app, old, Action::RetrySaving);
        action(&mut app, old, Action::CopyDetails);
        assert_eq!(app.modal_top().unwrap().id, current);
        assert_eq!(app.editor_clipboard, "kept");
        // Invalid actions for the live context are also rejected.
        action(&mut app, current, Action::RetrySaving);
        assert_eq!(app.last_dialog().unwrap().message, "replacement");
        Ok(())
    }
}
