//! Configuration loading, drafts and guarded publication.
use super::App;
use crate::config::Config;

impl App {
    pub fn apply_config(&mut self, config: Config) {
        self.shortcuts.clear();
        if self.config.restore_session != config.restore_session {
            self.session.cancel_restore();
        }

        let hidden_changed = self.config.show_hidden != config.show_hidden;
        self.config = config;
        crate::command_line::persistence::configure(self);
        crate::plugins::host::apply_enabled(self);
        self.clock.tick_with(self.config.datetime);
        for id in self
            .desktop
            .document_ids(crate::desktop::WindowKind::Editor)
        {
            if let Some(editor) = self.desktop.editor_mut(id) {
                editor.apply_preferences(self.config.editor);
            }
        }
        for (panel, sort) in self.panels.iter_mut().zip(self.config.sorts) {
            if panel.sort != sort {
                panel.set_sort(sort);
            }
        }
        if hidden_changed {
            self.refresh();
        }
    }

    pub fn open_settings(&mut self, kind: crate::settings::SettingsKind) {
        self.config.sorts = [self.panels[0].sort, self.panels[1].sort];
        let mut settings = crate::settings::Settings::new(kind, &self.config);
        if kind == crate::settings::SettingsKind::Plugins {
            settings.plugins = self
                .desktop
                .plugins
                .definitions()
                .map(|d| (d.id, d.title))
                .collect();
        }
        self.modals.set_settings(Some(settings));
    }

    pub fn load_config(&mut self) {
        self.read_config();
    }

    pub fn load_initial_config(&mut self) {
        self.load_initial_config_with_session(false);
    }
    pub fn load_initial_config_with_session(&mut self, bypass: bool) {
        if std::mem::replace(&mut self.welcome.startup_checked, true) {
            return;
        }
        if self.read_config() {
            crate::session::begin(self, bypass);
            if self.config_store.is_new_installation() {
                crate::welcome::open(self);
            }
        }
    }

    fn read_config(&mut self) -> bool {
        crate::associations::reload(self);
        match self.config_store.load() {
            Ok(config) => {
                self.apply_config(config);
                self.notice = "Desktop preferences loaded".into();
                true
            }
            Err(error) => {
                self.error(self.settings_error("Cannot load settings.", &error, false, false));
                false
            }
        }
    }

    fn settings_error(
        &self,
        summary: &'static str,
        error: &std::io::Error,
        exiting: bool,
        saving: bool,
    ) -> String {
        use crate::config::store::SaveIssue;
        use crate::error_report::{Outcome, Report};
        let issue = error
            .get_ref()
            .and_then(|cause| cause.downcast_ref::<SaveIssue>());
        let advice = match issue {
            _ if !saving => "Check that the configuration path is accessible and your account can read it. Repair the path or read permissions, then retry Options → Load desktop. Current preferences remain in memory; do not overwrite an unreadable configuration file.",
            Some(SaveIssue::Changed) => "The settings file changed on disk. Close this dialog, then choose Options → Load desktop to use the saved settings. This replaces your current preferences; note any changes you want to reapply, then use Options → Save desktop.",
            Some(SaveIssue::Locked(_)) => "Another DN instance may be saving. Close this dialog and wait for it to finish, then try Options → Save desktop. If all other DN instances are closed and the lock remains, remove only the .lock file beside the configuration file shown above, then retry. Do not remove an active lock.",
            None => match error.kind() {
                std::io::ErrorKind::PermissionDenied => "Check that your account can write both the configuration file and its parent directory. Remove their read-only restriction or repair ownership/permissions using your system tools, then retry Options → Save desktop. Reloading settings will not fix write permissions.",
                std::io::ErrorKind::ReadOnlyFilesystem => "The configuration filesystem is read-only. Make it writable or reconnect the drive, then retry Options → Save desktop. Reloading settings will not make it writable.",
                std::io::ErrorKind::StorageFull => "Free space on the filesystem containing the configuration file, then retry Options → Save desktop. Reloading settings will not free space.",
                std::io::ErrorKind::NotADirectory | std::io::ErrorKind::IsADirectory => "The configuration path has the wrong file type. Check the path shown above: its parent must be a directory and the configuration must be a regular file. Move the conflicting item aside only after preserving it, then retry.",
                _ => "Check the configuration path and the original cause below. Repair the path or filesystem problem before retrying Options → Save desktop. Load desktop only when you intend to replace current preferences with those saved on disk.",
            },
        };
        let mut report =
            Report::new(summary, error.to_string(), advice).outcome(Outcome::PreferencesRetained);
        if let Ok(path) = self.config_store.path() {
            report = report.path("Configuration", path);
        }
        let mut message = report.render(self.config.language);
        message.push_str("\n\n");
        message.push_str(self.config.language.text(if exiting {
            "Exit cancelled. Close / Esc returns to DN. Retry Save desktop, or open Options → Configuration → System Setup and turn off Save settings on exit to exit without saving."
        } else {
            "Close / Esc returns to DN; your current preferences remain in memory. To exit without saving them, open Options → Configuration → System Setup and turn off Save settings on exit for this session."
        }));
        message
    }
    fn save_session_config(&mut self, force: bool) -> std::io::Result<bool> {
        let mut config = self.config.clone();
        config.session = crate::session::capture(self)?;
        config.invalid_session = false;
        let changed = self.config_store.save(&config, force)?;
        self.config.session = config.session;
        self.config.invalid_session = false;
        Ok(changed)
    }
    pub fn save_config(&mut self) {
        self.config.sorts = [self.panels[0].sort, self.panels[1].sort];
        match self.save_session_config(true) {
            Ok(_) => {
                if let Ok(path) = self.config_store.path() {
                    self.notice = format!("Settings saved to {}", path.display());
                }
            }
            Err(error) => {
                let message = self.settings_error("Cannot save settings.", &error, false, true);
                crate::dialog::recovery::error(
                    self,
                    message,
                    crate::dialog::recovery::Context::SettingsSave,
                );
            }
        }
    }

    /// Called only after the existing unsaved-document / operation exit guards.
    pub fn save_settings_on_exit(&mut self) -> bool {
        if !self.config.save_on_exit {
            return true;
        }
        self.config.sorts = [self.panels[0].sort, self.panels[1].sort];
        match self.save_session_config(false) {
            Ok(_) => true,
            Err(error) => {
                self.abort_quit();
                let message = self.settings_error("Cannot save settings.", &error, true, true);
                crate::dialog::recovery::error(
                    self,
                    message,
                    crate::dialog::recovery::Context::SettingsSave,
                );
                false
            }
        }
    }
}
