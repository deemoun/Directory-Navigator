//! Snapshot-only support reports. Default output uses an allowlist, never raw causes.
use crate::{app::App, localization::Language};

pub(crate) struct Preview {
    pub language: Language,
    public: Vec<(&'static str, String)>,
    paths: Vec<(&'static str, String)>,
    pub include_paths: bool,
    pub lines: Vec<String>,
    pub offset: usize,
    pub rows: usize,
    pub horizontal: u16,
}
impl Preview {
    pub fn capture(app: &App) -> Self {
        let mut public = vec![
            (
                "Application",
                format!("{} {}", crate::APPLICATION_NAME, crate::DISPLAY_VERSION),
            ),
            ("Operating system", std::env::consts::OS.into()),
            ("Architecture", std::env::consts::ARCH.into()),
            (
                "Terminal size",
                format!("{} × {}", app.utilities.size.0, app.utilities.size.1),
            ),
            ("Terminal backend", "Crossterm".into()),
            (
                "External tools",
                "Not probed; use Plugin diagnostics for tool checks".into(),
            ),
            (
                "Audio support",
                if cfg!(feature = "audio") {
                    "Included"
                } else {
                    "Unavailable in this build"
                }
                .into(),
            ),
            (
                "Acoustic support",
                if cfg!(feature = "acoustic") {
                    "Included"
                } else {
                    "Unavailable in this build"
                }
                .into(),
            ),
            (
                "Note Trainer support",
                if cfg!(feature = "note-trainer") {
                    "Included"
                } else {
                    "Unavailable in this build"
                }
                .into(),
            ),
        ];
        #[cfg(target_os = "linux")]
        {
            public.push((
                "Terminal mode",
                if app.console_mouse.console {
                    "Linux virtual console"
                } else {
                    "No virtual console detected"
                }
                .into(),
            ));
            public.push(("Mouse input", app.console_mouse.source().into()));
        }
        #[cfg(not(target_os = "linux"))]
        public.push(("Mouse input", "Terminal".into()));
        for definition in app.desktop.plugins.definitions() {
            public.push((
                definition.title,
                if app.config.plugin_enabled(definition.id) {
                    "Enabled"
                } else {
                    "Disabled"
                }
                .into(),
            ));
        }
        if let Some(result) = &app.last_operation {
            let progress = match result {
                Ok(p) => {
                    public.push(("Last file operation", "Completed".into()));
                    p
                }
                Err(e) => {
                    public.push(("Last file operation", format!("{:?}", e.kind)));
                    public.push(("Error advice", crate::error_report::Report::new("File operation did not finish.", "", "Review completed items before retrying. Refresh the panels and check the source and destination.").io(e.kind).advice_key().into()));
                    &e.progress
                }
            };
            public.push(("Recorded processed items", progress.files.to_string()));
            public.push(("Skipped", progress.skipped.to_string()));
            public.push(("Phase", progress.phase.caption().into()));
        }
        let mut paths = vec![(
            "Active directory",
            app.panels[app.active].path.to_string_lossy().into_owned(),
        )];
        if let Some(info) = &app.utility_state().information {
            for (name, value) in &info.fields {
                let label = match name.as_str() {
                    "Home directory" => "Home directory",
                    "Executable path" => "Executable path",
                    "Configuration file" => "Configuration file",
                    "Recovery directory" => "Recovery directory",
                    "Temporary directory" => "Temporary directory",
                    _ => continue,
                };
                if paths.len() < 8 {
                    paths.push((label, value.clone()));
                }
            }
        }
        let mut preview = Self {
            language: app.config.language,
            public,
            paths,
            include_paths: false,
            lines: Vec::new(),
            offset: 0,
            rows: 10,
            horizontal: 0,
        };
        preview.rebuild(app.config.language);
        preview
    }
    pub fn rebuild(&mut self, lang: Language) {
        self.language = lang;
        let mut text = format!("{}\n{}\n", lang.text("Diagnostic report"), lang.text("Connection details, credentials, command history and raw error causes are excluded."));
        for (name, value) in &self.public {
            text.push_str(&format!(
                "{}: {}\n",
                lang.text(name),
                safe(&lang.message(value))
            ));
        }
        text.push_str(&format!(
            "\n{}\n",
            lang.text(if self.include_paths {
                "Personal paths included; review before sharing."
            } else {
                "Personal paths hidden."
            })
        ));
        if self.include_paths {
            for (name, value) in &self.paths {
                text.push_str(&format!("{}: {}\n", lang.text(name), safe(value)));
            }
        }
        self.lines = text.lines().map(str::to_owned).collect();
        self.offset = 0;
        self.horizontal = 0;
    }
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }
    pub fn step(&mut self, amount: isize) {
        self.offset = self
            .offset
            .saturating_add_signed(amount)
            .min(self.lines.len().saturating_sub(self.rows));
    }
}
fn safe(value: &str) -> String {
    crate::filesystem::display_name(&value.chars().take(1024).collect::<String>())
}

/// Rendered dialog height excludes its native shadow row.
pub(crate) fn row_count(height: u16) -> usize {
    usize::from(height.saturating_sub(8)).max(1)
}

pub(crate) fn viewport(
    app: &App,
    area: crate::presentation::layout::Rect,
) -> crate::presentation::layout::Rect {
    crate::tool_windows::bounds(
        app,
        area,
        area.width.saturating_sub(4).min(100),
        area.height.saturating_sub(4).min(24),
    )
}
