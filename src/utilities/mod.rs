pub mod calculator;
pub mod characters;
pub mod information;
pub(crate) mod support_report;
use crate::{app::App, menu};
use characters::Page;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Calculator,
    Characters,
    System,
    Memory,
    Network,
    Plugins,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Close,
    Evaluate,
    Copy,
    Base(usize),
    Field,
    Page(Page),
    Cell(u8),
    Refresh,
    ReportOpen,
    ReportPaths,
    ReportCopy,
    ReportBack,
    InterfaceOpen,
    InterfaceAccept,
    InterfaceCancel,
    InterfacePick(u64, usize),
    CalculatorHelp,
    CalculatorHistory,
    CalculatorRecall(usize),
}
#[derive(Default)]
pub struct Utilities {
    pub modals: crate::modals::ModalStack,
    pub state: State,
}
impl std::ops::Deref for Utilities {
    type Target = State;
    fn deref(&self) -> &State {
        &self.state
    }
}
impl std::ops::DerefMut for Utilities {
    fn deref_mut(&mut self) -> &mut State {
        &mut self.state
    }
}
#[derive(Default)]
pub struct State {
    pub chart: characters::Chart,
    pub information: Option<information::Information>,
    pub size: (u16, u16),
    pub focus: usize,
    pub notice: String,
    pub(crate) report: Option<support_report::Preview>,
}
pub fn open(app: &mut App, kind: Kind) {
    if kind == Kind::Calculator {
        crate::plugins::host::open(app, crate::plugins::CALCULATOR);
        return;
    }
    menu::close(app);
    app.modals.set_quick_search(None);
    let tool = match kind {
        Kind::Characters => crate::tool_windows::Kind::Characters,
        Kind::System => crate::tool_windows::Kind::System,
        Kind::Memory => crate::tool_windows::Kind::Memory,
        Kind::Network => crate::tool_windows::Kind::Network,
        Kind::Plugins => crate::tool_windows::Kind::PluginDiagnostics,
        Kind::Calculator => unreachable!(),
    };
    if !crate::tool_windows::open(app, tool, None) {
        return;
    }
    app.set_utility_dialog(Some(kind));
    if kind == Kind::Characters {
        let page = app.utilities.chart.page;
        let cells = app.utilities.chart.cells;
        app.utility_state_mut().chart.page = page;
        app.utility_state_mut().chart.cells = cells;
    }
    app.utility_state_mut().notice.clear();
    app.utility_state_mut().report = None;
    app.utility_state_mut().focus = 0;
    app.utility_state_mut().chart.focus = 0;
    if matches!(
        kind,
        Kind::System | Kind::Memory | Kind::Network | Kind::Plugins
    ) {
        app.utility_state_mut().information = None;
        refresh(app);
    } else {
        app.utility_state_mut().information = None;
    }
}
fn refresh(app: &mut App) {
    if app
        .utility_state()
        .information
        .as_ref()
        .is_some_and(|i| i.loading())
    {
        return;
    }
    let kind = match app.utility_dialog() {
        Some(Kind::System) => information::Kind::System,
        Some(Kind::Memory) => information::Kind::Memory,
        Some(Kind::Network) => information::Kind::Network,
        Some(Kind::Plugins) => information::Kind::Plugins,
        _ => return,
    };
    let request = if kind == information::Kind::Plugins {
        information::Information::open_plugins(crate::plugins::diagnostics::Input::capture(app))
    } else {
        information::Information::open_with_config(
            kind,
            app.desktop.tool(app.desktop.target()).map_or_else(
                || app.panels[app.active].path.clone(),
                |t| t.source_directory.clone(),
            ),
            app.utilities.size,
            app.config_store
                .path()
                .ok()
                .map(std::path::Path::to_path_buf),
        )
    };
    match request {
        Ok(mut info) => {
            if let Some(previous) = &app.utility_state().information {
                info.retain_interface(previous);
            }
            if kind == information::Kind::Network {
                app.utility_state_mut().focus = 0;
            }
            #[cfg(target_os = "linux")]
            let info = {
                let mut info = info;
                if kind == information::Kind::System {
                    info.set_terminal_fields(app.console_mouse.fields());
                }
                info
            };
            if app.desktop.tool(app.desktop.target()).is_some() {
                info.requests
                    .bind(crate::requests::Owner::Document(app.desktop.target()));
            } else if let Some(modal) = app.utilities.modals.infos().last() {
                info.requests.bind(crate::requests::Owner::Modal(modal.id));
            }
            app.utility_state_mut().information = Some(info);
        }
        Err(e) => app.error(format!("Cannot start information worker: {e}")),
    }
}
pub fn poll(app: &mut App) -> bool {
    let language = app.config.language;
    if app
        .utility_state()
        .report
        .as_ref()
        .is_some_and(|r| r.language != language)
    {
        app.utility_state_mut()
            .report
            .as_mut()
            .unwrap()
            .rebuild(language);
        return true;
    }
    let owner = if app
        .desktop
        .tool(app.desktop.target())
        .is_some_and(|t| t.kind.focus() == crate::focus::Focus::Utility)
    {
        Some(crate::requests::Owner::Document(app.desktop.target()))
    } else {
        app.utilities
            .modals
            .infos()
            .find(|m| m.focus == crate::focus::Focus::Utility)
            .map(|m| crate::requests::Owner::Modal(m.id))
    };
    if app
        .utility_state()
        .information
        .as_ref()
        .is_some_and(|info| Some(info.requests.owner()) != owner)
    {
        app.utility_state_mut().information = None;
        return true;
    }
    app.utility_state_mut()
        .information
        .as_mut()
        .is_some_and(|i| i.poll())
}
/// Compatibility launcher/actions; the calculator controller lives in plugins.
pub fn calculator_target(a: Action) -> crate::mouse::Target {
    crate::mouse::Target::Plugin(
        crate::plugins::CALCULATOR,
        crate::plugins::ActionId(calculator_action(a).expect("calculator action").id()),
    )
}
fn calculator_action(a: Action) -> Option<crate::plugins::calculator::Action> {
    use crate::plugins::calculator::Action as C;
    Some(match a {
        Action::Close => C::Close,
        Action::Evaluate => C::Evaluate,
        Action::Copy => C::Copy,
        Action::Base(i) => C::Base(i),
        Action::Field => C::Field,
        Action::CalculatorHelp => C::Help,
        Action::CalculatorHistory => C::History,
        Action::CalculatorRecall(i) => C::Recall(i),
        _ => return None,
    })
}
pub fn action(app: &mut App, a: Action) {
    if crate::plugins::host::active(app).is_some_and(|b| b.plugin == crate::plugins::CALCULATOR) {
        if let Some(a) = calculator_action(a) {
            let b = crate::plugins::host::active(app).unwrap();
            crate::plugins::host::dispatch(
                app,
                b,
                crate::plugins::Event::Action(crate::plugins::ActionId(a.id())),
            );
        }
        return;
    }
    match a {
        Action::ReportOpen if app.utility_dialog() == Some(Kind::System) => {
            let preview = support_report::Preview::capture(app);
            app.utility_state_mut().report = Some(preview);
            app.utility_state_mut().notice.clear();
            app.utility_state_mut().focus = 5;
        }
        Action::ReportPaths => {
            let language = app.config.language;
            if let Some(report) = &mut app.utility_state_mut().report {
                report.include_paths = !report.include_paths;
                report.rebuild(language);
            }
        }
        Action::ReportCopy => {
            if let Some(report) = &app.utility_state().report {
                let text = report.text();
                crate::clipboard::copy(app, text);
                app.utility_state_mut().notice = app
                    .config
                    .language
                    .text("Report copied internally; system clipboard attempted when available.")
                    .into();
            }
        }
        Action::ReportBack => {
            app.utility_state_mut().report = None;
            app.utility_state_mut().focus = 2;
        }
        Action::Close => {
            app.utility_state_mut().report = None;
            app.set_utility_dialog(None);
            app.utility_state_mut().information = None;
        }
        Action::Copy => {
            if app.utility_dialog() != Some(Kind::Characters) {
                return;
            }
            match app
                .utility_state()
                .chart
                .copy_text()
                .ok_or("ASCII controls cannot be copied")
            {
                Ok(text) => {
                    crate::clipboard::copy(app, text);
                    app.utility_state_mut().notice = "Copied to DN internal clipboard".into();
                }
                Err(e) => app.utility_state_mut().notice = e.into(),
            }
        }
        Action::Page(page) => {
            app.utility_state_mut().chart.page = page;
            app.utility_state_mut().chart.focus = 0;
        }
        Action::Cell(cell) => {
            crate::turbo::characters::select(&mut app.utility_state_mut().chart, cell);
            app.utility_state_mut().chart.focus = 0;
        }
        Action::InterfaceOpen => {
            if let Some(info) = &mut app.utility_state_mut().information {
                if info.open_interfaces() {
                    app.utility_state_mut().focus = 3;
                }
            }
        }
        Action::InterfaceAccept | Action::InterfacePick(_, _) | Action::InterfaceCancel => {
            if let Some(info) = &mut app.utility_state_mut().information {
                if let Some(choice) = info.interface_choice {
                    if matches!(a, Action::InterfacePick(epoch, _) if epoch != info.interface_epoch)
                    {
                        return;
                    }
                    if a != Action::InterfaceCancel {
                        info.choose_interface(if let Action::InterfacePick(_, index) = a {
                            index
                        } else {
                            choice
                        });
                    }
                    info.interface_choice = None;
                    app.utility_state_mut().focus = 2;
                }
            }
        }
        Action::Refresh => refresh(app),
        _ => {}
    }
}
pub const CALCULATOR_HELP: &str = "Enter evaluates · Tab / Shift+Tab move focus\nAlt+P expression · Alt+E evaluate · Alt+C copy\nAlt+L close · F1 / Alt+H help\nUp/Down recall history while editing\nThe arrow button opens session history; Enter recalls\nDEC / HEX / BIN / OCT / EXP choose the copy format\nCtrl+C copies the full value to the internal clipboard\nLong values are shortened on screen, copied in full\nEXP is approximate scientific notation (15 significant digits)\nOperators: + - * / % ^ and parentheses\nFunctions: sqrt(), abs() · Bases: 0x, 0b, 0o\nOnly expressions are evaluated; commands are never run.";
pub fn key(app: &mut App, key: KeyEvent) {
    if app.utility_state().report.is_some() {
        if crate::dialog_controls::key(app, key, crate::focus::Focus::Utility) {
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            action(app, Action::ReportCopy);
            return;
        }
        if let Some(report) = &mut app.utility_state_mut().report {
            let rows = report.rows;
            match key.code {
                KeyCode::Up => report.step(-1),
                KeyCode::Down => report.step(1),
                KeyCode::PageUp => report.step(-(rows as isize)),
                KeyCode::PageDown => report.step(rows as isize),
                KeyCode::Home => {
                    report.offset = 0;
                    report.horizontal = 0;
                }
                KeyCode::End => report.step(isize::MAX),
                KeyCode::Left => report.horizontal = report.horizontal.saturating_sub(8),
                KeyCode::Right => report.horizontal = report.horizontal.saturating_add(8).min(2048),
                _ => {}
            }
        }
        return;
    }
    if let Some(info) = &mut app.utility_state_mut().information {
        if info.interface_choice.is_some() {
            match key.code {
                KeyCode::Up => info.step_interface(-1),
                KeyCode::Down => info.step_interface(1),
                KeyCode::Home => info.step_interface(isize::MIN),
                KeyCode::End => info.step_interface(isize::MAX),
                KeyCode::PageUp => info.step_interface(-6),
                KeyCode::PageDown => info.step_interface(6),
                KeyCode::Enter => action(app, Action::InterfaceAccept),
                KeyCode::Esc | KeyCode::Tab | KeyCode::BackTab => {
                    action(app, Action::InterfaceCancel)
                }
                _ => {}
            }
            return;
        }
    }
    if app.utility_dialog() == Some(Kind::Network)
        && app.utility_state().focus == 2
        && matches!(key.code, KeyCode::Up | KeyCode::Down)
    {
        action(app, Action::InterfaceOpen);
        return;
    }
    if crate::dialog_controls::key(app, key, crate::focus::Focus::Utility) {
        return;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        action(app, Action::Copy);
        return;
    }
    let mut command = None;
    match app.utility_dialog() {
        Some(Kind::Calculator) => {}
        Some(Kind::Characters) => {
            let chart = &mut app.utility_state_mut().chart;
            match key.code {
                code if chart.focus == 0 => {
                    crate::turbo::characters::key(chart, code);
                }
                _ => {}
            }
        }
        Some(Kind::System | Kind::Memory | Kind::Network | Kind::Plugins) => match key.code {
            KeyCode::Char('r') | KeyCode::F(5) => command = Some(Action::Refresh),
            code => {
                if let Some(info) = &mut app.utility_state_mut().information {
                    match code {
                        KeyCode::Up => info.step(-1),
                        KeyCode::Down => info.step(1),
                        KeyCode::PageUp => info.step(-(info.rows as isize)),
                        KeyCode::PageDown => info.step(info.rows as isize),
                        KeyCode::Home => {
                            info.offset = 0;
                            info.horizontal = 0;
                        }
                        KeyCode::End => info.step(isize::MAX),
                        KeyCode::Left => info.horizontal = info.horizontal.saturating_sub(8),
                        KeyCode::Right => info.horizontal = info.horizontal.saturating_add(8),
                        _ => {}
                    }
                }
            }
        },
        None => {}
    }
    if let Some(command) = command {
        action(app, command);
    }
}
pub fn mouse(app: &mut App, event: MouseEvent, target: Option<crate::mouse::Target>) {
    if app.utility_state().report.is_some() {
        match event.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(crate::mouse::Target::Utility(a)) = target {
                    action(app, a);
                }
            }
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                if let Some(report) = &mut app.utility_state_mut().report {
                    report.step(if event.kind == MouseEventKind::ScrollUp {
                        -3
                    } else {
                        3
                    });
                }
            }
            _ => {}
        }
        return;
    }
    if app
        .utility_state()
        .information
        .as_ref()
        .is_some_and(|i| i.interface_choice.is_some())
    {
        match event.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(crate::mouse::Target::Utility(Action::InterfacePick(epoch, index))) =
                    target
                {
                    action(app, Action::InterfacePick(epoch, index));
                } else {
                    action(app, Action::InterfaceCancel);
                }
            }
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                if let Some(info) = &mut app.utility_state_mut().information {
                    info.step_interface(if event.kind == MouseEventKind::ScrollUp {
                        -1
                    } else {
                        1
                    });
                }
            }
            _ => {}
        }
        return;
    }
    match event.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            if let Some(crate::mouse::Target::Utility(command)) = target {
                action(app, command);
            }
        }
        MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
            if let Some(info) = &mut app.utility_state_mut().information {
                info.step(if event.kind == MouseEventKind::ScrollUp {
                    -3
                } else {
                    3
                });
            }
        }
        _ => {}
    }
}
