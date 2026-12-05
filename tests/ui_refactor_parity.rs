//! Frozen shared-dialog frames. Window chrome/window-list fixtures reflect the
//! floating desktop; nested choices center over their parent. Surface targets
//! are checked by floating_windows rather than mixed into legacy control hashes.
//! Viewer backgrounds include Go to and F8 Encoding; editor frames show encoding
//! status, the encoding commands and their context-dependent availability.
//! Plugin preferences and editor frames include the approved music-opening and
//! Markdown-preview controls. Russian tool footers preserve every shortcut and
//! the full Close caption, including at 80 columns. System Setup includes the
//! session restoration selector and opt-in command history. History includes its
//! Cancel-first clear action. Turbo Vision 4.2 restores the clipped Russian
//! F8 Encoding footer; only the corresponding narrow editor frames changed.
mod support;
use dn::{
    editor::{self, EditorAction as A},
    layout,
    localization::Language,
    palette::PaletteProfile,
    presentation::layout::Rect,
    settings::SettingsKind,
    shortcuts::Profile,
    testing::Buffer,
    ui,
    viewer::{self, ViewMode, Viewer},
};
use std::io;
fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}
#[test]
fn shared_logic_preserves_native_frames() -> io::Result<()> {
    let acoustic_available = cfg!(all(
        feature = "acoustic",
        any(
            target_os = "macos",
            target_os = "linux",
            target_os = "windows"
        )
    ));
    let fixture = support::Fixture::new("logic-parity")?;
    let mut captures = String::new();
    for language in [Language::English, Language::Russian] {
        for palette in [PaletteProfile::ClassicDn, PaletteProfile::Terminal] {
            for profile in [Profile::ClassicDn, Profile::Mac] {
                for (w, h) in [(80, 25), (132, 40)] {
                    for case in 0..20 {
                        // Automatic's display name follows the host OS. These two
                        // dropdown goldens are macOS-specific; behavior is tested
                        // separately against the host's own Profile names.
                        if !cfg!(target_os = "macos") && matches!(case, 17 | 18) {
                            continue;
                        }
                        let mut a = fixture.app()?;
                        a.config.show_clock = false;
                        a.config.language = language;
                        a.config.palette = palette;
                        a.config.shortcuts = profile;
                        a.show_viewer(Viewer::from_contents(
                            "fixture.txt".into(),
                            viewer::from_bytes(
                                "alpha 界 e\u{301}\nbeta\n".as_bytes().to_vec(),
                                ViewMode::Text,
                            ),
                        ));
                        // Establish the actual desktop before opening children; placement
                        // now lasts for the presentation's lifetime.
                        let _ = layout::prepare(&mut a, Rect::new(0, 0, w, h));
                        match case {
                            0..=5 => a.open_settings(
                                [
                                    SettingsKind::System,
                                    SettingsKind::Interface,
                                    SettingsKind::FileManager,
                                    SettingsKind::Highlight,
                                    SettingsKind::Plugins,
                                    SettingsKind::Keyboard,
                                ][case],
                            ),
                            6 => viewer::action(&mut a, viewer::Action::Find),
                            7 => dn::utilities::open(&mut a, dn::utilities::Kind::Calculator),
                            8..=11 => {
                                editor::open(&mut a, true);
                                support::wait(&mut a);
                                editor::paste(&mut a, "alpha 界 e\u{301}\nbeta\n");
                                if case == 9 {
                                    editor::action(&mut a, A::Menu);
                                }
                                if case == 10 {
                                    editor::action(&mut a, A::Find);
                                }
                                if case == 11 {
                                    editor::action(&mut a, A::Help);
                                }
                            }
                            12 => dn::windowing::open(&mut a),
                            13 => dn::command_line::history::open(&mut a),
                            14 => {
                                for i in 0..25 {
                                    a.file_tools.histories.record(
                                        dn::file_tools::history::HistoryKind::Edit,
                                        format!("fixture-{i:02}.txt").into(),
                                    );
                                }
                                dn::file_tools::open_history(
                                    &mut a,
                                    dn::file_tools::history::HistoryKind::Edit,
                                );
                            }
                            15 => {
                                a.config.bookmarks[0] = Some("fixture".into());
                                dn::navigation_tools::open_bookmarks(&mut a);
                            }
                            16 => {
                                a.desktop.activate(dn::desktop::WindowId::MANAGER);
                                dn::palette::open(&mut a);
                            }
                            17 | 18 => {
                                a.open_settings(SettingsKind::Keyboard);
                                if case == 18 {
                                    a.modals.settings_mut().unwrap().keyboard_choice(false);
                                }
                                dn::settings::open_choice(&mut a, 0);
                            }
                            19 => {
                                a.open_settings(SettingsKind::Regional);
                                dn::settings::open_choice(&mut a, 1);
                            }
                            _ => unreachable!(),
                        }
                        let snapshot = layout::prepare(&mut a, Rect::new(0, 0, w, h));
                        let result = ui::render(&a, &snapshot);
                        if language == Language::Russian && w == 80 && matches!(case, 8..=10) {
                            let buffer = Buffer::rendered(ui::render(&a, &snapshot));
                            let footer: String = buffer
                                .content
                                .chunks(usize::from(w))
                                .last()
                                .unwrap()
                                .iter()
                                .map(|cell| cell.symbol())
                                .collect();
                            // Function-key prefixes vary by palette/shortcut profile;
                            // the encoding caption itself must never disappear.
                            assert!(
                                footer.contains("Коди"),
                                "Russian encoding caption must remain visible: {footer}"
                            );
                        }

                        // Verify the reason for intentional snapshot changes independently
                        // of hashes: new controls stay reachable and translations fit.
                        if matches!(case, 13..=15) {
                            let buffer = Buffer::rendered(ui::render(&a, &snapshot));
                            let footer = buffer
                                .content
                                .chunks(usize::from(w))
                                .last()
                                .unwrap()
                                .iter()
                                .map(|c| c.symbol())
                                .collect::<String>();
                            assert!(
                                footer
                                    .contains(&format!("Alt+F6 {}", language.text("Next window"))),
                                "{footer}"
                            );
                            assert!(
                                footer.contains(&format!("Esc {}", language.text("Close"))),
                                "{footer}"
                            );
                        }
                        if case == 11 {
                            let message = &a.last_dialog().expect("editor help").message;
                            assert!(message.contains("64"));
                            assert!(message.contains("1,000,000") || message.contains("1 000 000"));
                            assert!(!message.contains("16 MiB") && !message.contains("16 МиБ"));
                            assert!(message.contains("F8"));
                            if profile == Profile::Mac {
                                assert!(message.contains(if language == Language::English {
                                    "system clipboard"
                                } else {
                                    "буфер ОС"
                                }));
                            }
                        }
                        if case == 0 {
                            let buffer = Buffer::rendered(ui::render(&a, &snapshot));
                            let text = buffer
                                .content
                                .iter()
                                .map(|c| c.symbol())
                                .collect::<String>();
                            assert!(text.contains(language.text("Restore previous session")));
                            assert!(text.contains(language.text("Panels only")));
                            assert!(text.contains(language.text("Save command history")));
                            assert!(text.contains(
                                language.text("Command history is saved as plain text.")
                            ));
                            assert!(result
                                .hit_regions()
                                .iter()
                                .any(|(_, t)| *t == dn::mouse::Target::OpenSettingsChoice(3)));
                        }
                        if case == 13 {
                            assert!(result.hit_regions().iter().any(|(_, target)| *target
                                == dn::mouse::Target::CommandHistory(
                                    dn::command_line::history::Action::Clear
                                )));
                        }
                        if case == 2 {
                            let buffer = Buffer::rendered(ui::render(&a, &snapshot));
                            let text = buffer
                                .content
                                .iter()
                                .map(|c| c.symbol())
                                .collect::<String>();
                            assert!(text.contains(&dn::menu::plain(
                                language.text(dn::settings::Setting::TxtViewer.label())
                            )));
                            let row = a
                                .modals
                                .settings()
                                .unwrap()
                                .rows()
                                .iter()
                                .position(|s| *s == dn::settings::Setting::TxtViewer)
                                .unwrap();
                            assert!(result.hit_regions().iter().any(|(r, t)| *t
                                == dn::mouse::Target::Setting(row)
                                && r.width >= 60));
                        }
                        if case == 4 {
                            assert!(a
                                .modals
                                .settings()
                                .unwrap()
                                .draft
                                .plugin_enabled(dn::plugins::CACHE_LOCATIONS));
                            assert!(result
                                .hit_regions()
                                .iter()
                                .any(|(_, t)| *t == dn::mouse::Target::Setting(11)));
                            assert!(
                                result
                                    .hit_regions()
                                    .iter()
                                    .any(|(_, t)| *t == dn::mouse::Target::Setting(8)),
                                "Video Merge must have a reachable activation checkbox"
                            );
                            assert!(!a
                                .modals
                                .settings()
                                .unwrap()
                                .draft
                                .plugin_enabled(dn::plugins::VIDEO_MERGE));

                            assert!(
                                result
                                    .hit_regions()
                                    .iter()
                                    .any(|(_, target)| *target == dn::mouse::Target::Setting(9)),
                                "Bluetooth must have a reachable enable/disable checkbox"
                            );
                            assert!(a
                                .modals
                                .settings()
                                .unwrap()
                                .draft
                                .plugin_enabled(dn::plugins::BLUETOOTH_TRANSFERS));
                            assert_eq!(
                                result
                                    .hit_regions()
                                    .iter()
                                    .any(|(_, target)| *target == dn::mouse::Target::Setting(7)),
                                acoustic_available,
                                "Acoustic activation checkbox must reflect build availability"
                            );
                            let buffer = Buffer::rendered(ui::render(&a, &snapshot));
                            let text = buffer
                                .content
                                .iter()
                                .map(|c| c.symbol())
                                .collect::<String>();
                            assert!(
                                text.contains(language.text("Video Merge"))
                                    && text.contains(language.text("Bluetooth transfers")),
                                "{text}"
                            );
                            assert!(text.contains(language.text("Remote connections")), "{text}");
                            assert!(text.contains(language.text("Nearby transfers")), "{text}");
                            assert!(
                                text.contains(language.text("Play music files in internal player")),
                                "{text}"
                            );
                        }
                        if case == 8 {
                            assert!(result
                                .hit_regions()
                                .iter()
                                .any(|(_, t)| *t == dn::mouse::Target::Editor(A::MarkdownPreview)));
                        }
                        let normalize = |result: dn::ui::RenderedFrame| {
                            let cursor = result.cursor();
                            let hits = result
                                .hit_regions()
                                .iter()
                                .filter(|(_, t)| !matches!(t, dn::mouse::Target::Surface(..)))
                                .copied()
                                .collect::<Vec<_>>();
                            let mut buffer = Buffer::rendered(result);
                            if case == 16 {
                                // Colors belongs to the manager. Its exposed background
                                // contains temporary paths and asynchronous free-space data;
                                // freeze the dialog itself, not that unrelated environment.
                                let rect = snapshot
                                    .surfaces
                                    .iter()
                                    .find(|s| {
                                        matches!(
                                            s.id.key,
                                            dn::windowing::geometry::SurfaceKey::Modal(_)
                                        )
                                    })
                                    .unwrap()
                                    .bounds;
                                for y in 0..h {
                                    for x in 0..w {
                                        if !rect.contains((x, y).into()) {
                                            buffer.content[usize::from(y * w + x)] =
                                                Default::default();
                                        }
                                    }
                                }
                            }
                            if case == 19 {
                                // The regional preview samples wall-clock time. Freeze only its
                                // digits; punctuation, geometry, colors and other text stay exact.
                                let y = (h - 17) / 2 + 9;
                                for x in 0..w {
                                    let cell = &mut buffer.content[usize::from(y * w + x)];
                                    if cell.symbol().chars().all(|c| c.is_ascii_digit()) {
                                        cell.set_symbol("#");
                                    }
                                }
                            }
                            format!("{cursor:?}{hits:?}{buffer:?}")
                        };
                        if case == 16 {
                            assert!(
                                result
                                    .hit_regions()
                                    .iter()
                                    .any(|(_, t)| matches!(t, dn::mouse::Target::Colors(_))),
                                "color fixture must render the dialog"
                            );
                        }
                        let signature = normalize(result);
                        assert_eq!(signature, normalize(ui::render(&a, &snapshot)));
                        captures.push_str(&format!(
                            "{language:?}/{palette:?}/{profile:?}/{w}x{h}/{case}: {:016x}\n",
                            hash(&signature)
                        ));
                    }
                }
            }
        }
    }
    let expected = include_str!("fixtures/shared_logic_frames.txt")
        .lines()
        .filter(|line| {
            cfg!(target_os = "macos")
                || !matches!(
                    line.split(": ").next().unwrap().rsplit('/').next().unwrap(),
                    "17" | "18"
                )
        })
        .map(|line| {
            // Optional capabilities change their Plugins checkbox/availability,
            // never other settings or documents. Keep every variant explicit.
            let key = line.split_once(": ").unwrap().0;
            let note_available = cfg!(all(
                feature = "note-trainer",
                any(
                    target_os = "macos",
                    target_os = "linux",
                    target_os = "windows"
                )
            ));
            let variant = match (acoustic_available, note_available) {
                (true, true) => Some(include_str!("fixtures/note_acoustic_plugin_frames.txt")),
                (true, false) => Some(include_str!("fixtures/acoustic_plugin_frames.txt")),
                (false, true) => Some(include_str!("fixtures/note_plugin_frames.txt")),
                (false, false) => None,
            };
            if let Some(variant) = variant.filter(|_| key.ends_with("/4")) {
                variant
                    .lines()
                    .find(|candidate| {
                        candidate
                            .split_once(": ")
                            .is_some_and(|(name, _)| name == key)
                    })
                    .expect("explicit optional Plugins fixture")
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    assert_eq!(captures, expected);
    Ok(())
}
