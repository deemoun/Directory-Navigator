use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use dn::testing::{backend::TestBackend, Terminal};
use dn::{
    app::App,
    input, menu,
    mouse::{self, Target},
    ui,
    utilities::{
        self,
        calculator::{evaluate, Value},
        characters::{cp437, Chart, Page},
        information::{self, Information},
        Action, Kind,
    },
};
use std::{
    fs, io,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};
struct Temp(PathBuf);
impl Temp {
    fn new() -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "dn-utilities-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
    fn app(&self) -> io::Result<App> {
        let mut app = App::new(self.0.clone())?;
        wait(&mut app, |a| a.panels.iter().all(|p| !p.loading));
        Ok(app)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn wait(app: &mut App, done: impl Fn(&App) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done(app) {
        app.poll();
        assert!(Instant::now() < deadline, "background timeout");
        thread::sleep(Duration::from_millis(1));
    }
}
fn key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    input::handle(app, KeyEvent::new(code, modifiers));
}
fn draw(app: &mut App, w: u16, h: u16) -> io::Result<String> {
    let mut terminal = Terminal::new(TestBackend::new(w, h))?;
    terminal.draw(|f| ui::draw(f, app))?;
    for (r, _) in &app.mouse.regions {
        assert!(r.right() <= w && r.bottom() <= h);
    }
    Ok(terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect())
}
fn click(app: &mut App, target: Target) {
    let target = match target {
        Target::Utility(a)
            if app.desktop.active().kind
                == dn::desktop::WindowKind::Plugin(dn::plugins::CALCULATOR) =>
        {
            utilities::calculator_target(a)
        }
        t => t,
    };
    let r = app
        .mouse
        .regions
        .iter()
        .find(|(_, t)| *t == target)
        .expect("mouse target")
        .0;
    mouse::handle(
        app,
        MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: r.x,
            row: r.y,
            modifiers: KeyModifiers::NONE,
        },
    );
}
#[test]
fn calculator_precedence_functions_and_exact_integers() {
    for (text, n) in [
        ("2+3*4", 14),
        ("(2+3)*4", 20),
        ("2^3^2", 512),
        ("-2^2", -4),
        ("(-2)^2", 4),
        ("0xFF+0b10+0o7", 264),
        ("abs(-17)", 17),
        ("9223372036854775807", i64::MAX),
        ("-9223372036854775808", i64::MIN),
        ("-0x8000000000000000", i64::MIN),
        ("9007199254740993+2", 9007199254740995),
        ("9/3", 3),
        ("-17%5", -2),
    ] {
        assert_eq!(evaluate(text), Ok(Value::Integer(n)), "{text}");
    }
    for (text, n) in [
        ("sqrt(81)", 9.0),
        ("7/2", 3.5),
        ("2^-2", 0.25),
        ("1e2+2.5", 102.5),
        ("abs(-0.5)", 0.5),
    ] {
        assert_eq!(evaluate(text), Ok(Value::Real(n)), "{text}");
    }
}
#[test]
fn calculator_errors_limits_and_base_conversions() {
    for text in [
        "",
        "1+",
        "2 3",
        "1/0",
        "1%0",
        "sqrt(-1)",
        "0^-1",
        "(-1)^0.5",
        "1e999",
        "1e308*1e308",
        "9223372036854775808",
        "9223372036854775807+1",
        "-9223372036854775808/-1",
        "abs(-9223372036854775808)",
        "2^63",
        "2^999999999999",
        "0xZZ",
        "0b2",
        "0o8",
        "0x",
        "sin(1)",
        "1..2",
        "(1",
        "😀",
    ] {
        assert!(evaluate(text).is_err(), "{text}");
    }
    assert!(evaluate(&format!("{}1{}", "(".repeat(80), ")".repeat(80))).is_err());
    assert!(evaluate(&"1".repeat(3000)).is_err());
    assert_eq!(
        Value::Integer(i64::MIN).representations()[1],
        Ok("-0x8000000000000000".into())
    );
    assert_eq!(Value::Integer(-5).representations()[2], Ok("-0b101".into()));
    assert_eq!(Value::Real(4.0).representations()[3], Ok("0o4".into()));
    assert!(
        Value::Real(1e308).representations()[0]
            .as_ref()
            .unwrap()
            .len()
            < 40
    );
    assert!(Value::Real(3.5).representations()[1].is_err());
    assert!(Value::Real(9223372036854775808.0).representations()[1].is_err());
}
#[test]
fn calculator_history_bounded_unique_and_draft_recall() {
    let mut c = utilities::calculator::Calculator::default();
    for n in 0..105 {
        c.expression = n.to_string();
        c.evaluate();
    }
    assert_eq!(c.history.len(), 100);
    c.expression = "44".into();
    c.evaluate();
    assert_eq!(c.history.len(), 100);
    assert_eq!(c.history[0], "44");
    c.expression = "draft".into();
    c.recall(false);
    assert_eq!(c.expression, "draft");
    c.recall(true);
    assert_eq!(c.expression, "44");
    c.recall(true);
    assert_eq!(c.expression, "104");
    c.recall(false);
    c.recall(false);
    assert_eq!(c.expression, "draft");
    let before = c.history.clone();
    c.expression = "bad".into();
    c.evaluate();
    assert_eq!(c.history, before);
    assert!(c.copy_text().is_err());
}
#[test]
fn character_mapping_all_bytes_reference_fixture_and_controls() {
    let reference = include_str!("fixtures/cp437-high.txt")
        .lines()
        .map(|line| u32::from_str_radix(line, 16).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(reference.len(), 128);
    for b in 128..=255u8 {
        assert_eq!(cp437(b) as u32, reference[(b - 128) as usize], "byte {b}");
    }
    let mut chart = Chart::default();
    for byte in 0..=127 {
        chart.select(byte);
        assert_eq!(chart.mapped(byte), char::from(byte));
        assert_eq!(chart.copy_text().is_some(), (32..127).contains(&byte));
    }
    chart.page = Page::Cp437;
    for byte in 1..=255 {
        chart.select(byte);
        assert!(chart.copy_text().is_some());
        assert!(!cp437(byte).is_control());
    }
    for (b, c) in [
        (1, '☺'),
        (3, '♥'),
        (16, '►'),
        (24, '↑'),
        (31, '▼'),
        (127, '⌂'),
        (179, '│'),
        (219, '█'),
        (255, '\u{a0}'),
    ] {
        assert_eq!(cp437(b), c);
    }
    chart.select(0);
    assert!(chart.copy_text().is_none());
    chart.select(179);
    assert!(chart.details().contains("U+2502"));
    assert!(chart.details().contains("E2 94 82"));
}
#[test]
fn calculator_mouse_keyboard_paste_copy_reopen_and_editor_clipboard() -> io::Result<()> {
    let t = Temp::new()?;
    let mut app = t.app()?;
    draw(&mut app, 80, 25)?;
    key(&mut app, KeyCode::Char('k'), KeyModifiers::CONTROL);
    assert_eq!(
        app.desktop.active().kind,
        dn::desktop::WindowKind::Plugin(dn::plugins::CALCULATOR)
    );
    input::paste(&mut app, "(0x20+1)*2");
    key(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(
        app.desktop.plugins.calculator_mut().result,
        Some(Value::Integer(66))
    );
    let screen = draw(&mut app, 80, 25)?;
    assert!(screen.contains("HEX"));
    assert!(screen.contains("0x42"));
    click(&mut app, utilities::calculator_target(Action::Base(1)));
    click(&mut app, Target::Utility(Action::Copy));
    assert_eq!(app.editor_clipboard, "0x42");
    key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    key(&mut app, KeyCode::Char('k'), KeyModifiers::CONTROL);
    assert_eq!(
        app.desktop.plugins.calculator_mut().result,
        Some(Value::Integer(66))
    );
    draw(&mut app, 120, 40)?;
    click(&mut app, utilities::calculator_target(Action::Field));
    key(&mut app, KeyCode::Char('+'), KeyModifiers::NONE);
    assert!(app.desktop.plugins.calculator_mut().result.is_none());
    key(&mut app, KeyCode::Up, KeyModifiers::NONE);
    assert_eq!(
        app.desktop.plugins.calculator_mut().expression,
        "(0x20+1)*2"
    );
    key(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    key(&mut app, KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(app.editor_clipboard, "0x42");
    key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    dn::editor::open(&mut app, true);
    key(&mut app, KeyCode::Char('v'), KeyModifiers::CONTROL);
    assert_eq!(
        app.desktop
            .active_editor()
            .unwrap()
            .buffer
            .as_ref()
            .unwrap()
            .text,
        "0x42"
    );
    Ok(())
}
#[test]
fn character_grid_mouse_navigation_pages_copy_and_resize() -> io::Result<()> {
    let t = Temp::new()?;
    let mut app = t.app()?;
    key(&mut app, KeyCode::Char('b'), KeyModifiers::CONTROL);
    let screen = draw(&mut app, 80, 25)?;
    assert!(screen.contains("Copy disabled"));
    assert!(!app
        .mouse
        .regions
        .iter()
        .any(|(_, t)| *t == Target::Utility(Action::Copy)));
    click(&mut app, Target::Utility(Action::Cell(65)));
    draw(&mut app, 80, 25)?;
    click(&mut app, Target::Utility(Action::Copy));
    assert_eq!(app.editor_clipboard, "A");
    click(&mut app, Target::Utility(Action::Page(Page::Cp437)));
    draw(&mut app, 80, 25)?;
    click(&mut app, Target::Utility(Action::Cell(179)));
    draw(&mut app, 120, 40)?;
    click(&mut app, Target::Utility(Action::Copy));
    assert_eq!(app.editor_clipboard, "│");
    key(&mut app, KeyCode::Right, KeyModifiers::NONE);
    assert_eq!(app.utility_state().chart.selected(), 180);
    key(&mut app, KeyCode::Home, KeyModifiers::NONE);
    assert_eq!(app.utility_state().chart.selected(), 0);
    key(&mut app, KeyCode::End, KeyModifiers::NONE);
    assert_eq!(app.utility_state().chart.selected(), 255);
    utilities::action(&mut app, Action::Page(Page::Ascii));
    assert_eq!(app.utility_state().chart.selected(), 65);
    key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    utilities::open(&mut app, Kind::Characters);
    assert_eq!(app.utility_state().chart.selected(), 65);
    Ok(())
}
#[test]
fn linux_memory_parser_units_errors_and_overflow() {
    let text = "MemTotal: 1000 kB\nMemFree: 12 kB\nMemAvailable: 200 kB\nSwapTotal: 0 kB\n";
    assert_eq!(information::kib_field(text, "MemTotal"), Ok(1024000));
    assert_eq!(information::kib_field(text, "MemAvailable"), Ok(204800));
    assert_eq!(information::kib_field(text, "SwapTotal"), Ok(0));
    for text in [
        "",
        "Key: -1 kB",
        "Key: 1 MB",
        "Key: 1",
        "Key: 18446744073709551615 kB",
        "Key: 1 kB extra",
    ] {
        assert!(information::kib_field(text, "Key").is_err());
    }
}
#[test]
fn native_information_refresh_close_and_stale_replies() -> io::Result<()> {
    let t = Temp::new()?;
    let mut app = t.app()?;
    draw(&mut app, 80, 25)?;
    utilities::open(&mut app, Kind::System);
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| !i.loading())
    });
    let info = app.utility_state().information.as_ref().unwrap();
    assert!(info
        .fields
        .iter()
        .any(|(name, value)| name == "Terminal size" && value == "80 × 25"));
    assert!(info
        .fields
        .iter()
        .any(|(name, value)| name == "Active directory" && value == &t.0.to_string_lossy()));
    draw(&mut app, 120, 40)?;
    click(&mut app, Target::Utility(Action::Refresh));
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| !i.loading())
    });
    assert!(app
        .utility_state()
        .information
        .as_ref()
        .unwrap()
        .fields
        .iter()
        .any(|(k, v)| k == "Terminal size" && v == "120 × 40"));
    key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    assert!(app.utility_state().information.is_none());
    key(&mut app, KeyCode::Char('y'), KeyModifiers::ALT);
    utilities::open(&mut app, Kind::System);
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| !i.loading())
    });
    assert_eq!(
        app.utility_state().information.as_ref().unwrap().kind,
        information::Kind::System
    );
    utilities::open(&mut app, Kind::Memory);
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| !i.loading())
    });
    let fields = &app.utility_state().information.as_ref().unwrap().fields;
    assert!(fields.iter().any(|(k, _)| k == "Physical RAM"));
    assert!(fields.iter().any(|(k, _)| k == "DN resident memory"));
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        for label in ["Physical RAM", "DN resident memory"] {
            assert!(
                fields
                    .iter()
                    .any(|(k, v)| k == label && v.contains("bytes")),
                "{fields:?}"
            );
        }
    }
    draw(&mut app, 80, 25)?;
    let closing = app.desktop.active().id;
    click(&mut app, Target::Utility(Action::Refresh));
    draw(&mut app, 80, 25)?;
    click(&mut app, Target::Utility(Action::Close));
    thread::sleep(Duration::from_millis(10));
    app.poll();
    assert!(!app.desktop.contains(closing));
    Ok(())
}
#[test]
fn linux_diagnostic_fields_fit_and_localize_without_changing_on_redraw() -> io::Result<()> {
    use dn::{
        localization::Language,
        palette::{theme, PaletteProfile},
    };
    let t = Temp::new()?;
    for language in [Language::English, Language::Russian] {
        for profile in [
            PaletteProfile::ClassicDn,
            PaletteProfile::Custom(theme::DEFAULTS.map(|v| v ^ 1)),
        ] {
            let mut app = t.app()?;
            app.config.language = language;
            app.config.palette = profile;
            utilities::open(&mut app, Kind::System);
            wait(&mut app, |a| {
                a.utility_state()
                    .information
                    .as_ref()
                    .is_some_and(|info| !info.loading())
            });
            app.utility_state_mut().information.as_mut().unwrap().fields = [
                ("Terminal input", "/dev/tty2"),
                ("Terminal output", "/dev/tty2"),
                ("Terminal mode", "Linux virtual console"),
                (
                    "Color output",
                    "Console colors (16 foreground / 8 background)",
                ),
                ("GPM status", "GPM unavailable: fixture error"),
                ("Audio device", "Not probed; opened only on Play"),
                ("Effective locale", "C.UTF-8 (LANG)"),
                ("DN text output", "UTF-8"),
                ("Console display decoding", "Not verified"),
                ("Keyboard mode", "K_UNICODE (3)"),
                ("Russian alphabet mappings", "64/66; U+0401 U+0451"),
                ("Console frame mappings", "12/12"),
                ("Cyrillic sample", "Привет, Ёжик! / Test 123"),
            ]
            .map(|(name, value)| (name.into(), value.into()))
            .to_vec();
            for (width, height) in [(80, 25), (132, 40), (40, 12), (80, 25)] {
                let screen = draw(&mut app, width, height)?;
                if width >= 80 {
                    assert!(screen.contains("/dev/tty2"));
                    assert!(screen.contains(language.text("Linux virtual console")));
                    assert!(screen
                        .contains(language.text("Console colors (16 foreground / 8 background)")));
                    assert!(screen.contains(language.text("Not probed; opened only on Play")));
                    assert!(screen.contains("fixture error"));
                    assert!(screen.contains("64/66; U+0401 U+0451"));
                    assert!(screen.contains("K_UNICODE (3)"));
                    assert!(screen.contains(language.text("Not verified")));
                }
                let fields = app
                    .utility_state()
                    .information
                    .as_ref()
                    .unwrap()
                    .fields
                    .clone();
                for _ in 0..3 {
                    assert_eq!(draw(&mut app, width, height)?, screen);
                    assert_eq!(
                        app.utility_state().information.as_ref().unwrap().fields,
                        fields
                    );
                }
            }
            key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
            assert!(app.utility_state().information.is_none());
        }
    }
    Ok(())
}

#[test]
fn information_long_fields_scroll_sanitization_and_unavailable() -> io::Result<()> {
    let t = Temp::new()?;
    let mut app = t.app()?;
    utilities::open(&mut app, Kind::System);
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| !i.loading())
    });
    let info = app.utility_state_mut().information.as_mut().unwrap();
    info.fields = (0..40)
        .map(|n| {
            (
                format!("Field {n}"),
                format!("{}\x1b[31m", "长".repeat(100)),
            )
        })
        .collect();
    info.fields
        .push(("Missing".into(), "Unavailable: injected failure".into()));
    let screen = draw(&mut app, 80, 25)?;
    assert!(!screen.contains('\x1b'));
    key(&mut app, KeyCode::End, KeyModifiers::NONE);
    assert!(draw(&mut app, 80, 25)?.contains("Unavailable: injected failure"));
    key(&mut app, KeyCode::Right, KeyModifiers::NONE);
    assert_eq!(
        app.utility_state().information.as_ref().unwrap().horizontal,
        8
    );
    draw(&mut app, 130, 40)?;
    let mut info = Information::open(information::Kind::System, t.0.clone(), (80, 25))?;
    let deadline = Instant::now() + Duration::from_secs(5);
    while info.loading() {
        info.poll();
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    Ok(())
}
#[test]
fn utility_menus_modal_precedence_editor_keys_and_small_terminal() -> io::Result<()> {
    let t = Temp::new()?;
    let mut app = t.app()?;
    for kind in [
        Kind::Calculator,
        Kind::Characters,
        Kind::System,
        Kind::Memory,
        Kind::Network,
    ] {
        assert!(menu::items(2).iter().any(|i| i.action
            == if kind == Kind::Calculator {
                menu::Action::Plugin(dn::plugins::CALCULATOR)
            } else {
                menu::Action::Utility(kind)
            }));
        menu::execute(&mut app, menu::Action::Utility(kind));
        draw(&mut app, 80, 25)?;
        draw(&mut app, 120, 40)?;
        draw(&mut app, 60, 15)?;
        utilities::action(&mut app, Action::Close);
    }
    key(&mut app, KeyCode::F(6), KeyModifiers::CONTROL);
    assert_eq!(app.panels[0].sort, dn::panel::SortMode::Size);
    utilities::open(&mut app, Kind::Calculator);
    app.error("top dialog");
    key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(
        app.desktop.active().kind,
        dn::desktop::WindowKind::Plugin(dn::plugins::CALCULATOR)
    );
    key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    assert!(app.utility_dialog().is_none());
    dn::editor::open(&mut app, true);
    key(&mut app, KeyCode::Char('b'), KeyModifiers::CONTROL);
    assert!(app.utility_dialog().is_none());
    assert!(app.desktop.active_editor().is_some());
    Ok(())
}

#[test]
fn calculator_scientific_copy_keeps_exact_decimal_and_preserves_clipboard_on_error(
) -> io::Result<()> {
    for (value, expected) in [
        (Value::Integer(0), "0.00000000000000E+0000"),
        (Value::Integer(-66), "-6.60000000000000E+0001"),
        (Value::Real(0.125), "1.25000000000000E-0001"),
        (Value::Real(1e308), "1.00000000000000E+0308"),
    ] {
        assert_eq!(value.scientific(), expected);
    }
    let t = Temp::new()?;
    let mut app = t.app()?;
    utilities::open(&mut app, Kind::Calculator);
    input::paste(&mut app, "9007199254740993");
    utilities::action(&mut app, Action::Evaluate);
    utilities::action(&mut app, Action::Copy);
    assert_eq!(app.editor_clipboard, "9007199254740993");
    utilities::action(&mut app, Action::Base(4));
    utilities::action(&mut app, Action::Copy);
    assert_eq!(app.editor_clipboard, "9.00719925474099E+0015");
    app.desktop.plugins.calculator_mut().focus = 0;
    app.desktop.plugins.calculator_mut().expression.clear();
    app.desktop.plugins.calculator_mut().cursor = 0;
    input::paste(&mut app, "1/0");
    utilities::action(&mut app, Action::Evaluate);
    key(&mut app, KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(app.editor_clipboard, "9.00719925474099E+0015");
    assert!(app.desktop.plugins.calculator_mut().error.is_some());
    Ok(())
}
#[test]
fn calculator_history_dropdown_recalls_without_evaluation_and_returns_to_draft() -> io::Result<()> {
    let t = Temp::new()?;
    let mut app = t.app()?;
    utilities::open(&mut app, Kind::Calculator);
    draw(&mut app, 80, 25)?;
    click(
        &mut app,
        utilities::calculator_target(Action::CalculatorHistory),
    );
    assert!(draw(&mut app, 80, 25)?.contains("No expression history"));
    input::paste(&mut app, "not inserted");
    assert!(app.desktop.plugins.calculator_mut().expression.is_empty());
    key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    assert!(!app.desktop.plugins.calculator_mut().history_open);
    assert_eq!(
        app.desktop.active().kind,
        dn::desktop::WindowKind::Plugin(dn::plugins::CALCULATOR)
    );
    for expression in ["1+2", "sqrt(81)"] {
        let calc = &mut app.desktop.plugins.calculator_mut();
        calc.expression = expression.into();
        calc.cursor = expression.len();
        utilities::action(&mut app, Action::Evaluate);
    }
    app.desktop.plugins.calculator_mut().expression = "draft 界".into();
    app.desktop.plugins.calculator_mut().cursor = "draft 界".len();
    app.desktop.plugins.calculator_mut().result = None;
    utilities::action(&mut app, Action::CalculatorHistory);
    key(&mut app, KeyCode::End, KeyModifiers::NONE);
    key(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(app.desktop.plugins.calculator_mut().expression, "1+2");
    assert!(app.desktop.plugins.calculator_mut().result.is_none());
    key(&mut app, KeyCode::Down, KeyModifiers::NONE);
    key(&mut app, KeyCode::Down, KeyModifiers::NONE);
    assert_eq!(app.desktop.plugins.calculator_mut().expression, "draft 界");
    utilities::action(&mut app, Action::CalculatorHistory);
    draw(&mut app, 80, 25)?;
    click(
        &mut app,
        utilities::calculator_target(Action::CalculatorRecall(0)),
    );
    assert_eq!(app.desktop.plugins.calculator_mut().expression, "sqrt(81)");
    assert!(app.desktop.plugins.calculator_mut().result.is_none());
    assert!(!app.desktop.plugins.calculator_mut().history_open);
    Ok(())
}
#[test]
fn calculator_classic_layout_results_help_mouse_focus_and_resize() -> io::Result<()> {
    use dn::{
        focus::{self, Focus},
        localization::Language,
        palette::PaletteProfile,
    };
    let t = Temp::new()?;
    for language in [Language::English, Language::Russian] {
        for profile in [PaletteProfile::ClassicDn, PaletteProfile::Terminal] {
            let mut app = t.app()?;
            app.config.language = language;
            app.config.palette = profile;
            utilities::open(&mut app, Kind::Calculator);
            input::paste(&mut app, "9223372036854775807");
            utilities::action(&mut app, Action::Evaluate);
            for (w, h) in [(80, 25), (120, 40), (80, 25)] {
                let mut terminal = Terminal::new(TestBackend::new(w, h))?;
                terminal.draw(|f| ui::draw(f, &mut app))?;
                let field = app
                    .mouse
                    .regions
                    .iter()
                    .find(|(_, t)| *t == utilities::calculator_target(Action::Field))
                    .unwrap()
                    .0;
                let evaluate = app
                    .mouse
                    .regions
                    .iter()
                    .find(|(_, t)| *t == utilities::calculator_target(Action::Evaluate))
                    .unwrap()
                    .0;
                let b = terminal.backend().buffer();
                let history = app
                    .mouse
                    .regions
                    .iter()
                    .find(|(_, t)| *t == utilities::calculator_target(Action::CalculatorHistory))
                    .unwrap()
                    .0;
                assert_eq!(b[(history.x, history.y)].bg, profile.color(9));
                assert_eq!(history.height, 1);
                assert_eq!(b[(history.right() - 1, history.y)].symbol(), "▼");
                for x in history.x..history.right() {
                    assert_eq!(
                        b[(x, history.y + 1)].symbol(),
                        "─",
                        "history must not overwrite the expression border"
                    );
                    assert_eq!(b[(x, history.y + 1)].bg, profile.color(7));
                }
                for (row, target) in &app.mouse.regions {
                    if row.width == 11
                        && matches!(
                            target,
                            Target::Plugin(
                                dn::plugins::CALCULATOR,
                                dn::plugins::ActionId(100..=104)
                            )
                        )
                    {
                        for x in row.x..row.right() {
                            assert_eq!(
                                b[(x, row.y)].bg,
                                profile.color(7),
                                "embedded radio background"
                            );
                        }
                    }
                }
                assert_eq!(field.width, 60);
                assert_eq!(evaluate.y - field.y, 12);
                assert_eq!(b[(evaluate.x + 2, evaluate.y + 1)].bg, profile.color(0));
                assert_eq!(b[(evaluate.x + 2, evaluate.y + 1)].symbol(), " ");
                assert_eq!(
                    b[(field.x, field.y)].bg,
                    profile.color(if profile == PaletteProfile::ClassicDn {
                        0
                    } else {
                        1
                    })
                );
                assert!(app
                    .mouse
                    .regions
                    .iter()
                    .all(|(r, _)| r.right() <= w && r.bottom() <= h));
                for action in [
                    Action::Evaluate,
                    Action::Copy,
                    Action::Close,
                    Action::CalculatorHelp,
                    Action::CalculatorHistory,
                    Action::Base(4),
                ] {
                    assert!(app
                        .mouse
                        .regions
                        .iter()
                        .any(|(_, t)| *t == utilities::calculator_target(action)));
                }
                let screen: String = b.content.iter().map(|c| c.symbol()).collect();
                assert!(screen.contains(language.text("Expression")));
                assert!(screen.contains(language.text("Copy as")));
                assert!(screen.contains("EXP"));
                assert!(
                    screen.contains('…'),
                    "long binary value should be visibly shortened"
                );
            }
            click(&mut app, utilities::calculator_target(Action::Base(2)));
            click(&mut app, Target::Utility(Action::Copy));
            assert_eq!(app.editor_clipboard, format!("0b{}", "1".repeat(63)));
            key(&mut app, KeyCode::Tab, KeyModifiers::NONE);
            assert_eq!(app.desktop.plugins.calculator_mut().focus, 4);
            key(&mut app, KeyCode::Down, KeyModifiers::NONE);
            assert_eq!(app.desktop.plugins.calculator_mut().base, 4);
            draw(&mut app, 80, 25)?;
            click(
                &mut app,
                utilities::calculator_target(Action::CalculatorHelp),
            );
            assert_eq!(focus::current(&app), Focus::Message);
            input::paste(&mut app, "blocked");
            assert_eq!(
                app.desktop.plugins.calculator_mut().expression,
                "9223372036854775807"
            );
            key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
            assert_eq!(focus::current(&app), Focus::Plugin);
            key(&mut app, KeyCode::F(1), KeyModifiers::NONE);
            assert_eq!(focus::current(&app), Focus::Message);
            key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
            draw(&mut app, 60, 15)?;
            assert_eq!(
                app.desktop.active().kind,
                dn::desktop::WindowKind::Plugin(dn::plugins::CALCULATOR)
            );
            draw(&mut app, 80, 25)?;
            key(&mut app, KeyCode::Char('e'), KeyModifiers::ALT);
            assert_eq!(
                app.desktop.plugins.calculator_mut().result,
                Some(Value::Integer(i64::MAX))
            );
        }
    }
    Ok(())
}

#[test]
fn native_character_table_is_read_only_clipped_and_rejects_stale_page_hits() -> io::Result<()> {
    use dn::{layout, presentation::layout::Rect};
    let temp = Temp::new()?;
    let mut app = temp.app()?;
    utilities::open(&mut app, Kind::Characters);
    utilities::action(&mut app, Action::Page(Page::Cp437));
    utilities::action(&mut app, Action::Cell(179));
    let snapshot = layout::prepare_window(
        &mut app,
        Rect::new(7, 3, 80, 25),
        Rect::new(0, 0, 82, 26),
        Instant::now(),
    );
    let before = (
        app.utility_state().chart.page,
        app.utility_state().chart.cells,
        app.utility_state().chart.focus,
    );
    let first = ui::render(&app, &snapshot);
    assert!(first
        .hit_regions()
        .iter()
        .all(|(r, _)| r.x >= 7 && r.y >= 3 && r.right() <= 82 && r.bottom() <= 26));
    let second = ui::render(&app, &snapshot);
    assert_eq!(
        dn::testing::Buffer::rendered(first),
        dn::testing::Buffer::rendered(second)
    );
    assert_eq!(
        before,
        (
            app.utility_state().chart.page,
            app.utility_state().chart.cells,
            app.utility_state().chart.focus
        )
    );
    draw(&mut app, 80, 25)?;
    let old = app
        .mouse
        .regions
        .iter()
        .find(|(_, target)| *target == Target::Utility(Action::Cell(255)))
        .unwrap()
        .0;
    let published = app.mouse.frame.unwrap();
    utilities::action(&mut app, Action::Page(Page::Ascii));
    layout::update(&mut app);
    assert_ne!(app.layout_revision, published.revision);
    mouse::handle(
        &mut app,
        MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: old.x,
            row: old.y,
            modifiers: KeyModifiers::NONE,
        },
    );
    assert_eq!(
        app.utility_state().chart.selected(),
        0,
        "old CP437 row cannot select an ASCII byte"
    );
    assert_eq!(
        app.utility_state().chart.cells[1],
        179,
        "other page retains its selection"
    );
    Ok(())
}

#[test]
fn system_information_keeps_paths_without_network_interface_details() -> io::Result<()> {
    let t = Temp::new()?;
    let mut app = t.app()?;
    utilities::open(&mut app, Kind::System);
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| !i.loading())
    });
    let fields = &app.utility_state().information.as_ref().unwrap().fields;
    assert!(fields.iter().any(|(k, _)| k == "Configuration file"));
    assert!(!fields.iter().any(|(k, _)| matches!(
        k.as_str(),
        "Internet reachability" | "Interface" | "MAC address" | "IPv4" | "IPv6" | "DNS servers"
    )));
    Ok(())
}

#[test]
fn network_information_has_its_own_refreshable_window_and_localized_controls() -> io::Result<()> {
    let t = Temp::new()?;
    let mut app = t.app()?;
    utilities::open(&mut app, Kind::System);
    let system = app.desktop.active().id;
    utilities::open(&mut app, Kind::Network);
    let network = app.desktop.active().id;
    assert_ne!(system, network);
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| !i.loading())
    });
    let info = app.utility_state().information.as_ref().unwrap();
    assert_eq!(info.kind, information::Kind::Network);
    assert!(info
        .fields
        .iter()
        .any(|(k, _)| k == "Internet reachability"));
    assert!(!info.fields.iter().any(|(k, _)| matches!(
        k.as_str(),
        "Application" | "Configuration file" | "GPM status"
    )));
    for language in [
        dn::localization::Language::English,
        dn::localization::Language::Russian,
    ] {
        app.config.language = language;
        for palette in [
            dn::palette::PaletteProfile::ClassicDn,
            dn::palette::PaletteProfile::Terminal,
        ] {
            app.config.palette = palette;
            for (w, h) in [(80, 25), (132, 40), (40, 12), (80, 25)] {
                let first = draw(&mut app, w, h)?;
                for _ in 0..3 {
                    assert_eq!(first, draw(&mut app, w, h)?);
                }
                if w >= 80 {
                    assert!(first.contains(language.text("Network Information")));
                    assert!(first.contains(language.text("Download")));
                    assert!(first.contains(language.text("Upload")));
                }
            }
        }
    }
    key(&mut app, KeyCode::End, KeyModifiers::NONE);
    let info = app.utility_state().information.as_ref().unwrap();
    assert_eq!(info.offset, info.fields.len().saturating_sub(info.rows));
    let info = app.utility_state_mut().information.as_mut().unwrap();
    if let Some(last) = info
        .network
        .as_ref()
        .and_then(|n| n.adapters.len().checked_sub(1))
    {
        info.choose_interface(last);
    }
    let selected = app
        .utility_state()
        .information
        .as_ref()
        .unwrap()
        .selected_key();
    draw(&mut app, 80, 25)?;
    click(&mut app, Target::Utility(Action::Refresh));
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| !i.loading())
    });
    assert_eq!(app.desktop.active().id, network);
    if let Some(key) = selected {
        let info = app.utility_state().information.as_ref().unwrap();
        if info
            .network
            .as_ref()
            .is_some_and(|n| n.adapters.iter().any(|a| a.key == key))
        {
            assert_eq!(info.selected_key(), Some(key));
        }
    }
    key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(app.desktop.active().id, system);
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| !i.loading())
    });
    assert_eq!(
        app.utility_state().information.as_ref().unwrap().kind,
        information::Kind::System
    );
    Ok(())
}

#[test]
fn network_interface_dropdown_selects_one_adapter_and_cancels_without_changes() -> io::Result<()> {
    use dn::network::information::{Adapter, InterfaceKey, Snapshot};
    let t = Temp::new()?;
    let mut app = t.app()?;
    utilities::open(&mut app, Kind::Network);
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| !i.loading())
    });
    let adapters = (0..20)
        .map(|index| Adapter {
            key: InterfaceKey {
                index,
                name: format!("eth{index}"),
            },
            label: format!("Adapter {index} — Сеть Ёё"),
            fields: vec![("IPv4".into(), format!("192.0.2.{index}"))],
        })
        .collect();
    let info = app.utility_state_mut().information.as_mut().unwrap();
    info.network = Some(Snapshot {
        adapters,
        notices: vec![],
    });
    info.choose_interface(0);
    for language in [
        dn::localization::Language::English,
        dn::localization::Language::Russian,
    ] {
        app.config.language = language;
        for (width, height) in [(80, 25), (132, 40), (40, 12), (80, 25)] {
            draw(&mut app, width, height)?;
            utilities::action(&mut app, Action::InterfaceOpen);
            key(&mut app, KeyCode::End, KeyModifiers::NONE);
            let first = draw(&mut app, width, height)?;
            for _ in 0..3 {
                assert_eq!(first, draw(&mut app, width, height)?);
            }
            key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
            assert_eq!(
                app.utility_state()
                    .information
                    .as_ref()
                    .unwrap()
                    .selected_interface,
                0
            );
        }
    }
    utilities::action(&mut app, Action::InterfaceOpen);
    let old_epoch = app
        .utility_state()
        .information
        .as_ref()
        .unwrap()
        .interface_epoch;
    key(&mut app, KeyCode::End, KeyModifiers::NONE);
    key(&mut app, KeyCode::Enter, KeyModifiers::NONE);
    let info = app.utility_state().information.as_ref().unwrap();
    assert_eq!(info.selected_interface, 19);
    assert_eq!(info.fields, vec![("IPv4".into(), "192.0.2.19".into())]);
    utilities::action(&mut app, Action::InterfaceOpen);
    utilities::action(&mut app, Action::InterfacePick(old_epoch, 0));
    assert_eq!(
        app.utility_state()
            .information
            .as_ref()
            .unwrap()
            .selected_interface,
        19
    );
    draw(&mut app, 80, 25)?;
    let epoch = app
        .utility_state()
        .information
        .as_ref()
        .unwrap()
        .interface_epoch;
    click(&mut app, Target::Utility(Action::InterfacePick(epoch, 19)));
    assert!(app
        .utility_state()
        .information
        .as_ref()
        .unwrap()
        .interface_choice
        .is_none());
    let info = app.utility_state_mut().information.as_mut().unwrap();
    info.network.as_mut().unwrap().adapters.clear();
    utilities::action(&mut app, Action::InterfaceOpen);
    assert!(app
        .utility_state()
        .information
        .as_ref()
        .unwrap()
        .interface_choice
        .is_none());
    Ok(())
}

#[test]
fn network_missing_counters_keep_their_reason_when_reselecting_the_adapter() -> io::Result<()> {
    use dn::network::{
        information::{Adapter, InterfaceKey, Snapshot},
        traffic::State,
    };
    let t = Temp::new()?;
    let mut app = t.app()?;
    utilities::open(&mut app, Kind::Network);
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| !i.loading())
    });
    let info = app.utility_state_mut().information.as_mut().unwrap();
    info.network = Some(Snapshot {
        adapters: vec![Adapter {
            key: InterfaceKey {
                index: 0,
                name: "dn-unavailable-fixture".into(),
            },
            label: "Unavailable fixture".into(),
            fields: vec![],
        }],
        notices: vec![],
    });
    info.choose_interface(0);
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| matches!(i.traffic.state(), State::Unavailable(_)))
    });
    let info = app.utility_state_mut().information.as_mut().unwrap();
    let fields = info.fields.clone();
    assert_eq!(
        fields
            .iter()
            .filter(|(key, _)| key == "Traffic counters")
            .count(),
        1
    );
    info.choose_interface(0);
    assert_eq!(info.fields, fields);
    for language in [
        dn::localization::Language::English,
        dn::localization::Language::Russian,
    ] {
        app.config.language = language;
        let first = draw(&mut app, 80, 25)?;
        assert!(first.contains(language.text("Traffic counters")));
        assert!(first.contains(language.text("Unavailable")));
        for _ in 0..3 {
            assert_eq!(first, draw(&mut app, 80, 25)?);
        }
    }
    Ok(())
}

#[test]
fn system_unicode_and_console_diagnostics_remain_reachable_across_pages() -> io::Result<()> {
    let t = Temp::new()?;
    let mut app = t.app()?;
    utilities::open(&mut app, Kind::System);
    wait(&mut app, |a| {
        a.utility_state()
            .information
            .as_ref()
            .is_some_and(|i| !i.loading())
    });
    // Reproduce the Linux snapshot on every host, including the system paths
    // added between Unicode diagnostics and the terminal/GPM status fields.
    let mut fields = (0..14)
        .map(|i| (format!("Metadata {i}"), "fixture".into()))
        .collect::<Vec<_>>();
    fields.extend(
        [
            ("DN text output", "UTF-8"),
            ("Console display decoding", "Not verified"),
            ("Cyrillic sample", "Привет, Ёжик! / Test 123"),
            ("Keyboard mode", "Not applicable outside a virtual console"),
            (
                "Russian alphabet mappings",
                "Not applicable outside a virtual console",
            ),
            (
                "Console frame mappings",
                "Not applicable outside a virtual console",
            ),
            ("Terminal size", "80 × 25"),
            ("Configured shell", "fixture"),
            ("Active directory", "fixture"),
            ("Home directory", "fixture"),
            ("Executable path", "fixture"),
            ("Temporary directory", "fixture"),
            ("Configuration file", "fixture"),
            ("Recovery directory", "fixture"),
            ("Temp Drive directory", "fixture"),
            ("Terminal mode", "No virtual console detected"),
            ("Color output", "Extended colors (indexed / RGB)"),
            ("Mouse input", "Terminal"),
            ("GPM status", "Not a Linux virtual console"),
        ]
        .into_iter()
        .map(|(k, v)| (k.into(), v.into())),
    );
    app.utility_state_mut().information.as_mut().unwrap().fields = fields;
    for language in [
        dn::localization::Language::English,
        dn::localization::Language::Russian,
    ] {
        app.config.language = language;
        for palette in [
            dn::palette::PaletteProfile::ClassicDn,
            dn::palette::PaletteProfile::Custom(
                dn::palette::theme::DEFAULTS.map(|color| color ^ 1),
            ),
        ] {
            app.config.palette = palette;
            for (width, height) in [(80, 25), (100, 32), (80, 25)] {
                draw(&mut app, width, height)?;
                key(&mut app, KeyCode::End, KeyModifiers::NONE);
                let bottom = draw(&mut app, width, height)?;
                assert!(bottom.contains(language.text("No virtual console detected")));
                assert!(bottom.contains(language.text("Extended colors (indexed / RGB)")));
                assert!(bottom.contains(language.text("Not applicable outside a virtual console")));
                if height == 25 {
                    assert!(!bottom.contains(language.text("Not verified")));
                }
                for _ in 0..3 {
                    assert_eq!(bottom, draw(&mut app, width, height)?);
                }
                key(&mut app, KeyCode::PageUp, KeyModifiers::NONE);
                let unicode = draw(&mut app, width, height)?;
                assert!(unicode.contains(&format!("{}: UTF-8", language.text("DN text output"))));
                assert!(unicode.contains(&format!(
                    "{}: {}",
                    language.text("Console display decoding"),
                    language.text("Not verified")
                )));
                assert!(unicode.contains("Привет, Ёжик! / Test 123"));
                assert!(unicode.contains(&format!(
                    "{}: {}",
                    language.text("Keyboard mode"),
                    language.text("Not applicable outside a virtual console")
                )));
                for _ in 0..3 {
                    assert_eq!(unicode, draw(&mut app, width, height)?);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn plugin_diagnostics_are_owned_localized_read_only_and_refreshable() -> io::Result<()> {
    let t = Temp::new()?;
    let mut app = t.app()?;
    // Explicit missing tools make this independent of installed programs/devices.
    let missing =
        t.0.join("missing executable")
            .to_string_lossy()
            .into_owned();
    app.config.video.ffmpeg = missing.clone();
    app.config.video.ffprobe = missing.clone();
    app.config.dos.executable = missing;
    let before = app.config.clone();
    for language in [
        dn::localization::Language::English,
        dn::localization::Language::Russian,
    ] {
        app.config.language = language;
        utilities::open(&mut app, Kind::Plugins);
        let owner = app.desktop.active().id;
        wait(&mut app, |a| {
            a.utility_state()
                .information
                .as_ref()
                .is_some_and(|i| !i.loading())
        });
        let fields = &app.utility_state().information.as_ref().unwrap().fields;
        assert!(fields.iter().any(|(k, v)| k == "FFmpeg" && !v.is_empty()));
        assert!(fields
            .iter()
            .any(|(k, v)| k == "Bluetooth device" && v.starts_with("Not probed")));
        for (w, h) in [(80, 25), (120, 35), (40, 12), (80, 25)] {
            let first = draw(&mut app, w, h)?;
            assert_eq!(first, draw(&mut app, w, h)?);
        }
        utilities::action(&mut app, Action::Refresh);
        // Complete while the manager is active: no focus stealing.
        app.desktop.activate(dn::desktop::WindowId::MANAGER);
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            app.poll();
            let done = app
                .desktop
                .tool(owner)
                .and_then(|t| t.information())
                .is_some_and(|i| !i.loading());
            if done {
                break;
            }
            assert!(Instant::now() < end);
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(app.desktop.active().id, dn::desktop::WindowId::MANAGER);
        app.desktop.activate(owner);
        utilities::action(&mut app, Action::Close);
    }
    app.config.language = before.language;
    assert_eq!(app.config, before);
    Ok(())
}

#[test]
fn diagnostic_report_preview_redacts_copies_and_restores_owned_information() -> io::Result<()> {
    let t = Temp::new()?;
    let mut app = t.app()?;
    utilities::open(&mut app, Kind::System);
    app.last_operation = Some(Err(dn::operations::OperationFailure {
        kind: io::ErrorKind::FileTooLarge,
        progress: Box::default(),
        message: format!("{} password=DO_NOT_SHARE host=SECRET_HOST", t.0.display()),
    }));
    draw(&mut app, 80, 25)?;
    let owner = app.desktop.active().id;
    click(&mut app, Target::Utility(Action::ReportOpen));
    assert_eq!(app.desktop.active().id, owner);
    utilities::action(&mut app, Action::ReportCopy);
    assert!(app.editor_clipboard.contains(dn::DISPLAY_VERSION));
    assert!(app.editor_clipboard.contains("FileTooLarge"));
    assert!(app.editor_clipboard.contains("Personal paths hidden."));
    for secret in [
        t.0.to_string_lossy().as_ref(),
        "DO_NOT_SHARE",
        "SECRET_HOST",
    ] {
        assert!(!app.editor_clipboard.contains(secret));
    }
    let snapshot = app.editor_clipboard.clone();
    input::handle(&mut app, KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
    assert!(draw(&mut app, 80, 25)?.contains("Personal paths hidden."));

    for language in [
        dn::localization::Language::English,
        dn::localization::Language::Russian,
    ] {
        app.config.language = language;
        for (w, h) in [(80, 25), (110, 35), (48, 16), (80, 25)] {
            let mut terminal = Terminal::new(TestBackend::new(w, h))?;
            terminal.draw(|f| ui::draw(f, &mut app))?;
            let frame = terminal.backend().buffer().content.clone();
            terminal.draw(|f| ui::draw(f, &mut app))?;
            assert_eq!(frame, terminal.backend().buffer().content);
        }
    }
    utilities::action(&mut app, Action::ReportCopy);
    assert_eq!(snapshot, app.editor_clipboard);
    utilities::action(&mut app, Action::ReportPaths);
    utilities::action(&mut app, Action::ReportCopy);
    assert!(app
        .editor_clipboard
        .contains(t.0.to_string_lossy().as_ref()));
    assert!(
        !app.editor_clipboard.contains("DO_NOT_SHARE")
            && !app.editor_clipboard.contains("SECRET_HOST")
    );
    input::handle(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert_eq!(app.utility_dialog(), Some(Kind::System));
    utilities::action(&mut app, Action::ReportOpen);
    utilities::action(&mut app, Action::ReportCopy);
    assert!(!app
        .editor_clipboard
        .contains(t.0.to_string_lossy().as_ref()));
    Ok(())
}
