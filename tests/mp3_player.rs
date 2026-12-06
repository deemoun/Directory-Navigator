//! Player UI and panel import use private fixtures; audio state has a fake backend in unit tests.
mod support;
use crossterm::event::{KeyCode as K, KeyModifiers as M, MouseButton, MouseEvent, MouseEventKind};
use dn::{
    app::App,
    desktop::{WindowId, WindowKind},
    input, layout, menu,
    mouse::{self, Target},
    palette::{theme::Slot, PaletteProfile},
    plugins::{ActionId, MP3_PLAYER},
    presentation::layout::Rect,
    windowing::{
        self,
        geometry::{Chrome, Surface, SurfaceKey},
        Arrangement,
    },
};
#[cfg(all(
    feature = "audio",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
use std::fs;
use std::io;
fn open(a: &mut App) -> WindowId {
    a.config.set_plugin_enabled(MP3_PLAYER, true);
    menu::execute(a, menu::Action::Plugin(MP3_PLAYER));
    let id = a.desktop.active().id;
    assert_eq!(a.desktop.active().kind, WindowKind::Plugin(MP3_PLAYER));
    id
}
fn surface(a: &mut App, id: WindowId, w: u16, h: u16) -> Surface {
    layout::prepare(a, Rect::new(0, 0, w, h))
        .surfaces
        .into_iter()
        .find(|s| s.id.key == SurfaceKey::Document(id))
        .unwrap()
}
fn pointer(a: &mut App, kind: MouseEventKind, x: u16, y: u16) {
    mouse::handle(
        a,
        MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers: M::NONE,
        },
    );
}
fn text(b: &dn::testing::Buffer) -> String {
    b.content.iter().map(|c| c.symbol()).collect()
}
#[test]
fn registered_singleton_has_declared_centered_geometry_and_resets_on_reopen() -> io::Result<()> {
    let f = support::Fixture::new("mp3-open")?;
    let mut a = f.app()?;
    support::draw(&mut a, 100, 32)?;
    let id = open(&mut a);
    support::draw(&mut a, 100, 32)?;
    let s = surface(&mut a, id, 100, 32);
    assert_eq!(s.bounds, Rect::new(32, 11, 36, 9));
    assert!(!s.maximized && !s.caps.resize && s.caps.zoom);
    assert_eq!(open(&mut a), id);
    support::modified(&mut a, K::Char('z'), M::ALT);
    assert_eq!(surface(&mut a, id, 100, 32).bounds.height, 18);
    let expanded = surface(&mut a, id, 100, 32).bounds;
    let small = surface(&mut a, id, 80, 25).bounds;
    assert_eq!((small.width, small.height), (66, 18));
    assert!(small.bottom() <= 24 && small.right() <= 80);
    assert_eq!(surface(&mut a, id, 100, 32).bounds, expanded);
    support::key(&mut a, K::Esc);
    assert!(!a.desktop.contains(id));
    let new = open(&mut a);
    assert_ne!(new, id);
    assert_eq!(
        surface(&mut a, new, 100, 32).bounds,
        Rect::new(32, 11, 36, 9)
    );
    Ok(())
}
#[cfg(not(feature = "audio"))]
#[test]
fn no_audio_build_keeps_unavailable_window_and_normal_association_opening() -> io::Result<()> {
    let f = support::Fixture::new("music-without-audio")?;
    std::fs::write(f.0.join("track.MP3"), b"external association text")?;
    std::fs::write(f.0.join("associations.conf"), ".mp3=@viewer\n")?;
    let mut a = f.app()?;
    a.config.mp3.play_on_enter = true; // Retain a preference from an audio build.
    let owner = open(&mut a);
    let compact = support::draw(&mut a, 80, 25)?;
    assert!(text(&compact).contains("Use an audio build. F1 Help."));
    support::modified(&mut a, K::Char('z'), M::ALT);
    let b = support::draw(&mut a, 80, 25)?;
    assert!(text(&b).contains("Audio playback is not included in this build"));
    assert!(text(&b).contains("Use a build with audio support. F1 Help."));
    for action in [2, 7, 8, 201] {
        assert!(!a
            .mouse
            .regions
            .iter()
            .any(|(_, t)| { *t == Target::Plugin(MP3_PLAYER, ActionId(action)) }));
    }
    support::key(&mut a, K::Esc);
    assert!(!a.desktop.contains(owner));
    menu::execute(&mut a, menu::Action::AddMp3);
    assert_eq!(a.desktop.active().kind, WindowKind::Manager);
    dn::associations::reload(&mut a);
    support::wait_until(&mut a, std::time::Duration::from_secs(5), |a| {
        !a.associations.busy()
    });
    a.panels[0].cursor = a.panels[0]
        .entries
        .iter()
        .position(|e| e.name == "track.MP3")
        .unwrap();
    support::key(&mut a, K::Enter);
    support::wait_until(&mut a, std::time::Duration::from_secs(5), |a| {
        a.desktop
            .active_viewer()
            .is_some_and(|v| v.contents.is_some())
    });
    assert!(support::text(&mut a, 80, 25)?.contains("external association text"));
    assert!(
        a.config.mp3.play_on_enter,
        "build capability must not erase preferences"
    );
    Ok(())
}
#[test]
fn every_zoom_entry_point_toggles_presentation_without_maximizing() -> io::Result<()> {
    let f = support::Fixture::new("mp3-zoom")?;
    let mut a = f.app()?;
    let id = open(&mut a);
    support::draw(&mut a, 100, 32)?;
    support::modified(&mut a, K::Char('z'), M::ALT);
    assert_eq!(surface(&mut a, id, 100, 32).bounds.height, 18);
    support::draw(&mut a, 100, 32)?;
    let sid = surface(&mut a, id, 100, 32).id;
    support::click(&mut a, Target::Surface(sid, Chrome::Zoom));
    assert_eq!(surface(&mut a, id, 100, 32).bounds.height, 9);
    support::draw(&mut a, 100, 32)?;
    let r = surface(&mut a, id, 100, 32).bounds;
    for _ in 0..2 {
        pointer(
            &mut a,
            MouseEventKind::Down(MouseButton::Left),
            r.x + 12,
            r.y,
        );
        pointer(&mut a, MouseEventKind::Up(MouseButton::Left), r.x + 12, r.y);
        support::draw(&mut a, 100, 32)?;
    }
    assert_eq!(surface(&mut a, id, 100, 32).bounds.height, 18);
    windowing::open(&mut a);
    support::draw(&mut a, 100, 32)?;
    support::click(&mut a, Target::Window(windowing::Action::Zoom));
    assert_eq!(surface(&mut a, id, 100, 32).bounds.height, 9);
    menu::execute(&mut a, menu::Action::WindowZoom);
    assert_eq!(surface(&mut a, id, 100, 32).bounds.height, 18);
    assert!(!surface(&mut a, id, 100, 32).maximized);
    Ok(())
}
#[test]
fn unavailable_actions_are_not_mouse_targets_and_help_keeps_owner() -> io::Result<()> {
    let f = support::Fixture::new("mp3-controls")?;
    let mut a = f.app()?;
    a.editor_clipboard = "keep".into();
    let id = open(&mut a);
    support::modified(&mut a, K::Char('z'), M::ALT);
    support::draw(&mut a, 100, 32)?;
    for n in [0, 1, 2, 3, 4, 6, 13] {
        assert!(!a
            .mouse
            .regions
            .iter()
            .any(|(_, t)| *t == Target::Plugin(MP3_PLAYER, ActionId(n))));
    }
    input::paste(&mut a, "界 fake.mp3");
    assert_eq!(a.editor_clipboard, "keep");
    support::key(&mut a, K::F(1));
    support::draw(&mut a, 100, 32)?;
    assert_eq!(
        a.desktop.active().kind,
        WindowKind::Tool(dn::tool_windows::Kind::Help)
    );
    support::key(&mut a, K::Esc);
    assert_eq!(a.desktop.active().id, id);
    Ok(())
}
#[test]
fn localized_frames_controls_and_palette_are_clipped_and_paint_is_immutable() -> io::Result<()> {
    let f = support::Fixture::new("mp3-frames")?;
    for language in [
        dn::localization::Language::English,
        dn::localization::Language::Russian,
    ] {
        for palette in [
            PaletteProfile::ClassicDn,
            PaletteProfile::ClassicDn.with_slot(Slot::DialogText, 0x1e),
        ] {
            let mut a = f.app()?;
            a.config.language = language;
            a.config.palette = palette;
            let id = open(&mut a);
            for (w, h) in [(80, 25), (132, 40)] {
                for expanded in [false, true] {
                    let snapshot = layout::prepare(&mut a, Rect::new(0, 0, w, h));
                    let frame = dn::ui::render(&a, &snapshot);
                    assert!(frame
                        .hit_regions()
                        .iter()
                        .all(|(r, _)| r.right() <= w && r.bottom() <= h));
                    let count=frame.hit_regions().iter().filter(|(_,t)|matches!(t,Target::Plugin(p,ActionId(n)) if *p==MP3_PLAYER && *n<15)).count();
                    assert_eq!(
                        count,
                        if expanded {
                            if cfg!(all(
                                feature = "audio",
                                any(
                                    target_os = "macos",
                                    target_os = "linux",
                                    target_os = "windows"
                                )
                            )) {
                                8
                            } else {
                                1
                            }
                        } else {
                            0
                        }
                    );
                    let b = dn::testing::Buffer::rendered(frame);
                    assert_eq!(
                        b,
                        dn::testing::Buffer::rendered(dn::ui::render(&a, &snapshot))
                    );
                    let s = surface(&mut a, id, w, h);
                    assert_eq!(b[(s.bounds.x, s.bounds.y)].symbol(), "╔");
                    assert_eq!(
                        b[(s.bounds.right() - 1, s.bounds.bottom() - 1)].symbol(),
                        "╝"
                    );
                    assert!(text(&b).contains(language.text("Music Player")));
                    if expanded {
                        assert!(text(&b).contains(language.text("Settings…")));
                    }
                    support::draw(&mut a, w, h)?;
                    support::modified(&mut a, K::Char('z'), M::ALT);
                }
            }
        }
    }
    Ok(())
}
#[test]
fn fixed_player_shares_arrangement_movement_and_stale_owner_guards() -> io::Result<()> {
    let f = support::Fixture::new("mp3-desktop")?;
    let mut a = f.app()?;
    dn::editor::open(&mut a, true);
    let editor = a.desktop.active().id;
    support::draw(&mut a, 160, 40)?;
    a.desktop.activate(WindowId::MANAGER);
    support::draw(&mut a, 160, 40)?;
    dn::tetris::open(&mut a);
    let game = a.desktop.active().id;
    let id = open(&mut a);
    support::draw(&mut a, 160, 40)?;
    for mode in [Arrangement::Tile, Arrangement::Cascade] {
        windowing::arrange(&mut a, mode);
        assert!(a.modal_top().is_none());
        assert_eq!(surface(&mut a, id, 160, 40).bounds.width, 36);
        assert_eq!(surface(&mut a, game, 160, 40).bounds.width, 54);
        assert!(a.desktop.contains(editor));
    }
    support::draw(&mut a, 100, 32)?;
    support::modified(&mut a, K::F(5), M::CONTROL);
    let s = surface(&mut a, id, 100, 32);
    let b = support::draw(&mut a, 100, 32)?;
    assert_eq!(b[(s.bounds.x, s.bounds.y)].fg, a.config.palette.color(10));
    support::key(&mut a, K::Esc);
    support::draw(&mut a, 100, 32)?;
    let stale = a.mouse.regions.clone();
    support::key(&mut a, K::Esc);
    assert!(!a.desktop.contains(id));
    let fresh = open(&mut a);
    support::draw(&mut a, 100, 32)?;
    a.mouse.regions = stale;
    support::click(&mut a, Target::Surface(s.id, Chrome::Close));
    assert!(a.desktop.contains(fresh));
    Ok(())
}

#[test]
fn plugin_settings_disable_retires_player_and_help_and_reenable_restores_menu() -> io::Result<()> {
    let f = support::Fixture::new("mp3-enable")?;
    let mut a = f.app()?;
    let old = open(&mut a);
    support::draw(&mut a, 100, 32)?;
    support::key(&mut a, K::F(1));
    support::draw(&mut a, 100, 32)?;
    assert!(a.modal_top().is_none());
    assert_eq!(
        a.desktop.active().kind,
        WindowKind::Tool(dn::tool_windows::Kind::Help)
    );
    let mut config = a.config.clone();
    config.set_plugin_enabled(MP3_PLAYER, false);
    a.apply_config(config);
    support::draw(&mut a, 100, 32)?;
    assert!(!a.desktop.contains(old) && a.modal_top().is_none());
    menu::open(&mut a, menu::root_index(menu::RootId::Utilities).unwrap());
    assert!(!menu::level_items(&a, 0)
        .iter()
        .any(|i| i.action == menu::Action::Plugin(MP3_PLAYER)));
    menu::close(&mut a);
    a.open_settings(dn::settings::SettingsKind::Plugins);
    support::draw(&mut a, 100, 32)?;
    support::click(&mut a, Target::Setting(1)); // calculator, MP3 player, Tetris
    support::draw(&mut a, 100, 32)?;
    support::click(&mut a, Target::AcceptSettings);
    assert!(a.config.plugin_enabled(MP3_PLAYER));
    assert!(!a
        .desktop
        .windows()
        .any(|w| w.kind == WindowKind::Plugin(MP3_PLAYER)));
    menu::open(&mut a, menu::root_index(menu::RootId::Utilities).unwrap());
    assert!(menu::level_items(&a, 0)
        .iter()
        .any(|i| i.action == menu::Action::Plugin(MP3_PLAYER)));
    menu::close(&mut a);
    assert_ne!(open(&mut a), old);
    Ok(())
}

fn show_playlist(a: &mut App) -> io::Result<WindowId> {
    let id = open(a);
    support::draw(a, 100, 32)?;
    support::modified(a, K::Char('z'), M::ALT);
    support::draw(a, 100, 32)?;
    support::click(a, Target::Plugin(MP3_PLAYER, ActionId(12)));
    support::draw(a, 100, 32)?;
    Ok(id)
}
fn action(a: &mut App, id: usize) -> io::Result<()> {
    support::draw(a, 100, 32)?;
    support::click(a, Target::Plugin(MP3_PLAYER, ActionId(id)));
    if matches!(id, 7 | 201) {
        support::finish_mp3_import(a)?;
    }
    Ok(())
}
fn page(a: &mut App, owner: WindowId, n: u64) -> bool {
    layout::prepare(a, Rect::new(0, 0, 100, 32))
        .surfaces
        .iter()
        .any(|s| s.id.key == SurfaceKey::Page(owner, n))
}
#[cfg(all(
    feature = "audio",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
#[test]
fn panel_import_live_removal_and_reopen_preserve_original_files() -> io::Result<()> {
    let f = support::Fixture::new("mp3-import")?;
    for name in ["one.mp3", "界.MP3", "ignore.txt"] {
        fs::write(f.0.join(name), b"not decoded until Play")?;
    }
    fs::create_dir(f.0.join("folder.mp3"))?;
    let mut a = f.app()?;
    a.config.set_plugin_enabled(MP3_PLAYER, true);
    a.panels[a.active].selected = ["one.mp3", "界.MP3", "ignore.txt", "folder.mp3"]
        .into_iter()
        .map(Into::into)
        .collect();
    menu::execute(&mut a, menu::Action::AddMp3);
    support::finish_mp3_import(&mut a)?;
    let id = a.desktop.active().id;
    support::draw(&mut a, 100, 32)?;
    support::modified(&mut a, K::Char('z'), M::ALT);
    action(&mut a, 12)?;
    let rows = support::text(&mut a, 100, 32)?;
    assert!(
        rows.contains("one.mp3") && rows.contains("界") && rows.contains(".MP3"),
        "{rows}"
    );
    assert_eq!(a.mouse.regions.iter().filter(|(_,t)|matches!(t,Target::Plugin(p,ActionId(n)) if *p==MP3_PLAYER && (1000..1064).contains(n))).count(),2);
    assert!(!rows.contains("--:-- │ ignore.txt") && !rows.contains("--:-- │ folder.mp3"));
    action(&mut a, 202)?;
    action(&mut a, 203)?;
    action(&mut a, 12)?;
    let b = support::draw(&mut a, 100, 32)?;
    let row = a
        .mouse
        .regions
        .iter()
        .find(|(_, t)| *t == Target::Plugin(MP3_PLAYER, ActionId(1000)))
        .unwrap()
        .0;
    let description = (row.x..row.right())
        .map(|x| b[(x, row.y)].symbol())
        .collect::<String>();
    assert!(
        !description.contains("one.mp3") && description.contains("界"),
        "{description}"
    );
    assert!(!a
        .mouse
        .regions
        .iter()
        .any(|(_, t)| *t == Target::Plugin(MP3_PLAYER, ActionId(1001))));
    action(&mut a, 203)?;
    support::key(&mut a, K::Esc);
    assert!(!a.desktop.contains(id));
    show_playlist(&mut a)?;
    assert!(support::text(&mut a, 100, 32)?.contains("Empty playlist"));
    assert_eq!(fs::read(f.0.join("one.mp3"))?, b"not decoded until Play");
    Ok(())
}
#[test]
fn empty_playlist_and_volume_pages_keep_focus_bounds_and_immutable_frames() -> io::Result<()> {
    let f = support::Fixture::new("mp3-pages")?;
    for language in [
        dn::localization::Language::English,
        dn::localization::Language::Russian,
    ] {
        for palette in [
            PaletteProfile::ClassicDn,
            PaletteProfile::ClassicDn.with_slot(Slot::DialogText, 0x1e),
        ] {
            let mut a = f.app()?;
            a.config.language = language;
            a.config.palette = palette;
            let id = show_playlist(&mut a)?;
            assert!(page(&mut a, id, 1));
            for (w, h) in [(80, 25), (132, 40)] {
                let snapshot = layout::prepare(&mut a, Rect::new(0, 0, w, h));
                let first = dn::testing::Buffer::rendered(dn::ui::render(&a, &snapshot));
                for _ in 0..3 {
                    assert_eq!(
                        first,
                        dn::testing::Buffer::rendered(dn::ui::render(&a, &snapshot))
                    );
                }
                support::draw(&mut a, w, h)?;
                for n in [2, 202, 221] {
                    assert!(!a
                        .mouse
                        .regions
                        .iter()
                        .any(|(_, t)| *t == Target::Plugin(MP3_PLAYER, ActionId(n))));
                }
            }
            action(&mut a, 203)?;
            if cfg!(all(
                feature = "audio",
                any(
                    target_os = "macos",
                    target_os = "linux",
                    target_os = "windows"
                )
            )) {
                action(&mut a, 11)?;
                assert!(!page(&mut a, id, 3));
                assert!(support::text(&mut a, 100, 32)?.contains("60%"));
                action(&mut a, 5)?;
                assert!(support::text(&mut a, 100, 32)?.contains("50%"));
            }
            support::key(&mut a, K::Esc);
            assert!(!a.desktop.contains(id));
        }
    }
    Ok(())
}

#[cfg(all(
    feature = "audio",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
#[test]
fn folder_tags_modes_info_and_cancel_use_owned_shared_controls() -> io::Result<()> {
    let f = support::Fixture::new("mp3-features")?;
    fs::create_dir(f.0.join("album"))?;
    let mut body = Vec::new();
    for (id, value) in [
        (b"TIT2", "Track title"),
        (b"TPE1", "Artist name"),
        (b"TALB", "Album name"),
    ] {
        let text = [vec![3], value.as_bytes().to_vec()].concat();
        body.extend(id);
        body.extend((text.len() as u32).to_be_bytes());
        body.extend([0, 0]);
        body.extend(text);
    }
    let size = body.len();
    let mut data = vec![
        b'I',
        b'D',
        b'3',
        3,
        0,
        0,
        ((size >> 21) & 127) as u8,
        ((size >> 14) & 127) as u8,
        ((size >> 7) & 127) as u8,
        (size & 127) as u8,
    ];
    data.extend(body);
    fs::write(f.0.join("album/song.MP3"), data)?;
    for language in [
        dn::localization::Language::English,
        dn::localization::Language::Russian,
    ] {
        for palette in [
            PaletteProfile::ClassicDn,
            PaletteProfile::ClassicDn.with_slot(Slot::DialogText, 0x1e),
        ] {
            let mut a = f.app()?;
            a.config.language = language;
            a.config.palette = palette;
            a.config.set_plugin_enabled(MP3_PLAYER, true);
            a.panels[a.active].selected.insert("album".into());
            menu::execute(&mut a, menu::Action::AddMp3);
            let id = a.desktop.active().id;
            assert!(page(&mut a, id, 5));
            for (w, h) in [(80, 25), (132, 40)] {
                let snapshot = layout::prepare(&mut a, Rect::new(0, 0, w, h));
                let first = dn::testing::Buffer::rendered(dn::ui::render(&a, &snapshot));
                for _ in 0..3 {
                    assert_eq!(
                        first,
                        dn::testing::Buffer::rendered(dn::ui::render(&a, &snapshot))
                    );
                }
            }
            action(&mut a, 500)?;
            a.poll();
            assert!(!page(&mut a, id, 5));
            support::draw(&mut a, 100, 32)?;
            support::modified(&mut a, K::Char('z'), M::ALT);
            assert!(!a
                .mouse
                .regions
                .iter()
                .any(|(_, t)| *t == Target::Plugin(MP3_PLAYER, ActionId(2))));
            menu::execute(&mut a, menu::Action::AddMp3);
            support::finish_mp3_import(&mut a)?;
            assert!(support::text(&mut a, 100, 32)?.contains("Artist name"));
            action(&mut a, 13)?;
            assert!(a.modal_top().is_some());
            let info = support::text(&mut a, 100, 32)?;
            assert!(info.contains("Album name") && info.contains("Track title"));
            support::key(&mut a, K::Esc);
            assert_eq!(a.desktop.active().id, id);
            action(&mut a, 10)?;
            action(&mut a, 14)?;
            assert!(page(&mut a, id, 8));
            action(&mut a, 811)?;
            assert!(!page(&mut a, id, 8));
            for (w, h) in [(80, 25), (132, 40)] {
                let snapshot = layout::prepare(&mut a, Rect::new(0, 0, w, h));
                let first = dn::testing::Buffer::rendered(dn::ui::render(&a, &snapshot));
                for _ in 0..3 {
                    assert_eq!(
                        first,
                        dn::testing::Buffer::rendered(dn::ui::render(&a, &snapshot))
                    );
                }
            }
            let text = support::text(&mut a, 100, 32)?;
            assert!(text.contains(language.text("Shuffle")) && text.contains(language.text("One")));
            action(&mut a, 12)?;
            assert!(support::text(&mut a, 100, 32)?.contains("Artist name"));
            support::key(&mut a, K::Esc);
            support::key(&mut a, K::Esc);
            assert!(!a.desktop.contains(id));
        }
    }
    Ok(())
}

#[cfg(all(
    feature = "audio",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
#[test]
fn enter_overrides_mp3_association_and_imports_only_current_file() -> io::Result<()> {
    let f = support::Fixture::new("mp3-enter")?;
    std::fs::write(
        f.0.join("chosen.MP3"),
        b"invalid audio, safe to open in test",
    )?;
    std::fs::write(f.0.join("marked.mp3"), b"not selected for playback")?;
    std::fs::write(f.0.join("associations.conf"), b".mp3 = @editor\n")?;
    let mut a = f.app()?;
    dn::associations::reload(&mut a);
    support::wait_until(&mut a, std::time::Duration::from_secs(5), |a| {
        !a.associations.busy()
    });
    a.config.set_plugin_enabled(MP3_PLAYER, true);
    a.config.mp3.play_on_enter = true;
    let cursor = a.panels[0]
        .entries
        .iter()
        .position(|e| e.name == "chosen.MP3")
        .unwrap();
    a.panels[0].mark_name("marked.mp3".into(), true);
    a.panels[0].cursor = cursor;
    support::draw(&mut a, 80, 25)?;
    support::key(&mut a, K::Enter);
    assert_eq!(a.desktop.active().kind, WindowKind::Plugin(MP3_PLAYER));
    assert!(a.desktop.document_ids(WindowKind::Editor).is_empty());
    support::finish_mp3_import(&mut a)?;
    support::draw(&mut a, 80, 25)?;
    // The deliberately invalid file may already expose its decoder error in
    // expanded mode. Otherwise expand explicitly after the import modal closes.
    let id = a.desktop.active().id;
    if surface(&mut a, id, 80, 25).bounds.height == 9 {
        support::modified(&mut a, K::Char('z'), M::ALT);
    }
    support::draw(&mut a, 80, 25)?;
    support::click(&mut a, Target::Plugin(MP3_PLAYER, ActionId(12)));
    let b = support::draw(&mut a, 80, 25)?;
    let rows = a.mouse.regions.iter().filter(|(_, target)| matches!(target,
        Target::Plugin(plugin, ActionId(row)) if *plugin == MP3_PLAYER && (1000..1064).contains(row)
    )).collect::<Vec<_>>();
    assert_eq!(rows.len(), 1, "Enter imports only the current file");
    let row = rows[0].0;
    let description = (row.x..row.right())
        .map(|x| b[(x, row.y)].symbol())
        .collect::<String>();
    assert!(description.contains("chosen.MP3"), "{description}");
    assert!(!description.contains("marked.mp3"));
    support::key(&mut a, K::Esc);
    support::key(&mut a, K::Esc);
    a.config.mp3.play_on_enter = false;
    a.open_current();
    support::wait_until(&mut a, std::time::Duration::from_secs(5), |a| {
        a.desktop.active().kind == WindowKind::Editor
    });
    support::wait(&mut a);
    assert_eq!(a.desktop.active().kind, WindowKind::Editor);
    Ok(())
}

#[cfg(all(
    feature = "audio",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
#[test]
fn setup_and_time_use_owned_controls_across_languages_sizes_and_palettes() -> io::Result<()> {
    for language in [
        dn::localization::Language::English,
        dn::localization::Language::Russian,
    ] {
        for palette in [
            PaletteProfile::ClassicDn,
            PaletteProfile::ClassicDn.with_slot(Slot::DialogText, 0x1e),
        ] {
            let f = support::Fixture::new("mp3-setup")?;
            let mut a = f.app()?;
            a.config.language = language;
            a.config.palette = palette;
            open(&mut a);
            support::draw(&mut a, 80, 25)?;
            support::modified(&mut a, K::Char('z'), M::ALT);
            for (w, h) in [(80, 25), (132, 40)] {
                support::draw(&mut a, w, h)?;
                support::click(&mut a, Target::Plugin(MP3_PLAYER, ActionId(8)));
                let before = support::draw(&mut a, w, h)?;
                assert!(text(&before).contains(language.text("Seek step (seconds)")));
                assert_eq!(before, support::draw(&mut a, w, h)?);
                support::click(&mut a, Target::Plugin(MP3_PLAYER, ActionId(603)));
                support::draw(&mut a, w, h)?;
                support::click(&mut a, Target::Plugin(MP3_PLAYER, ActionId(605)));
                support::key(&mut a, K::Esc);
                assert_eq!(a.config.mp3.seek_seconds, 5);
                support::draw(&mut a, w, h)?;
                support::click(&mut a, Target::Plugin(MP3_PLAYER, ActionId(9)));
                assert!(text(&support::draw(&mut a, w, h)?).contains(language.text("Remaining")));
                support::key(&mut a, K::Enter);
                assert!(text(&support::draw(&mut a, w, h)?).contains(language.text("Elapsed")));
            }
            support::draw(&mut a, 80, 25)?;
            support::click(&mut a, Target::Plugin(MP3_PLAYER, ActionId(8)));
            support::draw(&mut a, 80, 25)?;
            support::click(&mut a, Target::Plugin(MP3_PLAYER, ActionId(602)));
            support::draw(&mut a, 80, 25)?;
            support::click(&mut a, Target::Plugin(MP3_PLAYER, ActionId(605)));
            support::draw(&mut a, 80, 25)?;
            support::click(&mut a, Target::Plugin(MP3_PLAYER, ActionId(606)));
            assert_eq!(
                (a.config.mp3.seek_seconds, a.config.mp3.default_volume),
                (10, 60)
            );
        }
    }
    Ok(())
}

#[cfg(all(
    feature = "audio",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
#[test]
fn mixed_music_imports_keep_order_tags_lengths_and_ignore_unavailable_extensions() -> io::Result<()>
{
    let f = support::Fixture::new("music-mixed")?;
    fs::create_dir(f.0.join("album"))?;
    for (name, bytes) in [
        (
            "a.FLAC",
            include_bytes!("fixtures/music/tone.flac").as_slice(),
        ),
        (
            "b.wav",
            include_bytes!("fixtures/music/tone.wav").as_slice(),
        ),
        (
            "c.OGG",
            include_bytes!("fixtures/music/tone.ogg").as_slice(),
        ),
        ("d.mp3", include_bytes!("fixtures/mp3/tone.mp3").as_slice()),
        ("ignored.opus", b"unsupported".as_slice()),
    ] {
        fs::write(f.0.join("album").join(name), bytes)?;
    }
    let mut a = f.app()?;
    a.panels[0].selected.insert("album".into());
    a.config.set_plugin_enabled(MP3_PLAYER, true);
    menu::execute(&mut a, menu::Action::AddMp3);
    support::finish_mp3_import(&mut a)?;
    support::draw(&mut a, 80, 25)?;
    support::modified(&mut a, K::Char('z'), M::ALT);
    support::draw(&mut a, 80, 25)?;
    support::click(&mut a, Target::Plugin(MP3_PLAYER, ActionId(12)));
    let rows = text(&support::draw(&mut a, 80, 25)?);
    for title in ["FLAC", "WAV title", "Vorbis title", "d.mp3"] {
        assert!(rows.contains(title), "{title}: {rows}");
    }
    assert_eq!(rows.matches("00:12").count(), 4);
    assert!(!rows.contains("ignored.opus"));
    assert_eq!(a.mouse.regions.iter().filter(|(_,t)|matches!(t,Target::Plugin(id,ActionId(row)) if *id==MP3_PLAYER && (1000..1064).contains(row))).count(),4);
    support::key(&mut a, K::Esc);
    support::draw(&mut a, 80, 25)?;
    support::click(&mut a, Target::Plugin(MP3_PLAYER, ActionId(13)));
    let info = text(&support::draw(&mut a, 80, 25)?);
    assert!(
        info.contains("Music Track Info")
            && info.contains("DN test artist")
            && info.contains("Format tests")
    );
    assert_eq!(
        fs::read(f.0.join("album/a.FLAC"))?,
        include_bytes!("fixtures/music/tone.flac")
    );
    Ok(())
}

#[test]
fn music_menu_new_and_legacy_mnemonics_keep_the_existing_plugin_identity() -> io::Result<()> {
    for language in [
        dn::localization::Language::English,
        dn::localization::Language::Russian,
    ] {
        let f = support::Fixture::new("music-menu")?;
        let mut a = f.app()?;
        a.config.language = language;
        a.config.set_plugin_enabled(MP3_PLAYER, true);
        for ch in if language == dn::localization::Language::Russian {
            vec!['3', 's', 'з']
        } else {
            vec!['3', 's']
        } {
            menu::open(&mut a, menu::root_index(menu::RootId::Utilities).unwrap());
            menu::key(&mut a, K::Char(ch));
            assert_eq!(
                a.desktop.active().kind,
                WindowKind::Plugin(MP3_PLAYER),
                "{language:?}/{ch}"
            );
            support::draw(&mut a, 80, 25)?;
            support::key(&mut a, K::Esc);
        }
    }
    Ok(())
}

#[cfg(all(
    feature = "audio",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
#[test]
fn enter_and_double_click_route_new_extensions_to_music_player() -> io::Result<()> {
    let f = support::Fixture::new("music-opening")?;
    for name in ["a.FLAC", "b.WAVE", "c.oga"] {
        fs::write(f.0.join(name), b"not audio")?;
    }
    let mut a = f.app()?;
    a.config.set_plugin_enabled(MP3_PLAYER, true);
    a.config.mp3.play_on_enter = true;
    for name in ["a.FLAC", "b.WAVE", "c.oga"] {
        a.panels[0].cursor = a.panels[0]
            .entries
            .iter()
            .position(|e| e.name == name)
            .unwrap();
        support::draw(&mut a, 80, 25)?;
        if name == "a.FLAC" {
            support::key(&mut a, K::Enter);
        } else {
            let cursor = a.panels[0].cursor;
            let rect = a
                .mouse
                .regions
                .iter()
                .find(|(_, t)| *t == Target::Entry(0, cursor))
                .unwrap()
                .0;
            for _ in 0..2 {
                pointer(
                    &mut a,
                    MouseEventKind::Down(MouseButton::Left),
                    rect.x,
                    rect.y,
                );
                pointer(
                    &mut a,
                    MouseEventKind::Up(MouseButton::Left),
                    rect.x,
                    rect.y,
                );
            }
        }
        assert_eq!(
            a.desktop.active().kind,
            WindowKind::Plugin(MP3_PLAYER),
            "{name}"
        );
        support::finish_mp3_import(&mut a)?;
        support::draw(&mut a, 80, 25)?;
        support::key(&mut a, K::Esc);
    }
    Ok(())
}

#[cfg(all(
    feature = "audio",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
#[test]
fn music_file_picker_cancel_add_and_live_queue_keep_panel_context() -> io::Result<()> {
    let f = support::Fixture::new("music-picker")?;
    fs::write(
        f.0.join("choice.MP3"),
        include_bytes!("fixtures/mp3/tone.mp3"),
    )?;
    fs::write(f.0.join("ignore.txt"), b"unsupported")?;
    let mut a = f.app()?;
    let before = a
        .panels
        .iter()
        .map(|p| (p.path.clone(), p.cursor, p.selected.clone()))
        .collect::<Vec<_>>();
    let owner = show_playlist(&mut a)?;
    action(&mut a, 201)?;
    assert!(page(&mut a, owner, 7));
    input::paste(&mut a, "choice.MP3");
    support::key(&mut a, K::Esc);
    assert!(!page(&mut a, owner, 7));
    assert!(support::text(&mut a, 100, 32)?.contains("Empty playlist"));
    action(&mut a, 201)?;
    input::paste(&mut a, "choice.MP3");
    support::key(&mut a, K::Enter);
    support::finish_mp3_import(&mut a)?;
    assert!(!page(&mut a, owner, 7));
    let rows = support::text(&mut a, 100, 32)?;
    assert!(
        rows.contains("choice.MP3") && rows.contains("00:12"),
        "{rows}"
    );
    support::key(&mut a, K::Esc);
    action(&mut a, 7)?;
    assert!(page(&mut a, owner, 7));
    // Preparing and repeatedly painting a moved picker remains immutable.
    for (w, h) in [(80, 25), (132, 40), (50, 15), (80, 25)] {
        let snapshot = layout::prepare(&mut a, Rect::new(0, 0, w, h));
        let first = dn::testing::Buffer::rendered(dn::ui::render(&a, &snapshot));
        for _ in 0..3 {
            assert_eq!(
                first,
                dn::testing::Buffer::rendered(dn::ui::render(&a, &snapshot))
            );
        }
    }
    // Move the owned picker, then exercise its native Cancel button with mouse
    // coordinates translated back from the floating page.
    support::draw(&mut a, 100, 32)?;
    let original = layout::prepare(&mut a, Rect::new(0, 0, 100, 32))
        .surfaces
        .into_iter()
        .find(|s| s.id.key == SurfaceKey::Page(owner, 7))
        .unwrap()
        .bounds;
    pointer(
        &mut a,
        MouseEventKind::Down(MouseButton::Left),
        original.x + 10,
        original.y,
    );
    pointer(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        original.x + 12,
        original.y + 1,
    );
    pointer(
        &mut a,
        MouseEventKind::Up(MouseButton::Left),
        original.x + 12,
        original.y + 1,
    );
    let b = support::draw(&mut a, 100, 32)?;
    let moved = layout::prepare(&mut a, Rect::new(0, 0, 100, 32))
        .surfaces
        .into_iter()
        .find(|s| s.id.key == SurfaceKey::Page(owner, 7))
        .unwrap()
        .bounds;
    assert_ne!(moved, original);
    let (x, y) = (moved.y..moved.bottom())
        .find_map(|y| {
            let cells = (moved.x..moved.right())
                .map(|x| b[(x, y)].symbol())
                .collect::<Vec<_>>();
            cells
                .windows(6)
                .position(|w| w == ["C", "a", "n", "c", "e", "l"])
                .map(|i| (moved.x + i as u16 + 1, y))
        })
        .expect("native picker Cancel");
    pointer(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    pointer(&mut a, MouseEventKind::Up(MouseButton::Left), x, y);
    assert!(!page(&mut a, owner, 7));
    assert_eq!(
        a.panels
            .iter()
            .map(|p| (p.path.clone(), p.cursor, p.selected.clone()))
            .collect::<Vec<_>>(),
        before
    );
    assert_eq!(a.desktop.active().id, owner);
    Ok(())
}

#[cfg(all(
    feature = "audio",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
#[test]
fn repeat_selector_is_owned_cancellable_and_keyboard_mouse_accessible() -> io::Result<()> {
    for language in [
        dn::localization::Language::English,
        dn::localization::Language::Russian,
    ] {
        for palette in [
            PaletteProfile::ClassicDn,
            PaletteProfile::ClassicDn.with_slot(Slot::DialogList, 0x2e),
        ] {
            let f = support::Fixture::new("music-repeat-design")?;
            let mut a = f.app()?;
            a.config.language = language;
            a.config.palette = palette;
            let owner = open(&mut a);
            support::draw(&mut a, 80, 25)?;
            support::modified(&mut a, K::Char('z'), M::ALT);
            action(&mut a, 14)?;
            assert!(page(&mut a, owner, 8));
            for (w, h) in [(80, 25), (132, 40), (50, 15), (80, 25)] {
                let snapshot = layout::prepare(&mut a, Rect::new(0, 0, w, h));
                let first = dn::testing::Buffer::rendered(dn::ui::render(&a, &snapshot));
                assert!(first.content.iter().any(|c| !c.symbol().is_empty()));
                for _ in 0..3 {
                    assert_eq!(
                        first,
                        dn::testing::Buffer::rendered(dn::ui::render(&a, &snapshot))
                    );
                }
                if w >= 80 && h >= 25 {
                    assert!(snapshot
                        .surfaces
                        .iter()
                        .all(|s| s.bounds.right() <= w && s.bounds.bottom() <= h));
                }
            }
            support::draw(&mut a, 80, 25)?;
            support::key(&mut a, K::Down);
            support::key(&mut a, K::Enter);
            assert!(!page(&mut a, owner, 8));
            let b = support::draw(&mut a, 80, 25)?;
            let r = surface(&mut a, owner, 80, 25).bounds;
            let modes = (r.x..r.right())
                .map(|x| b[(x, r.y + 11)].symbol())
                .collect::<String>();
            assert!(modes.contains(language.text("One")), "{modes}");
            action(&mut a, 14)?;
            support::key(&mut a, K::Down);
            support::key(&mut a, K::Esc);
            assert!(!page(&mut a, owner, 8));
            let b = support::draw(&mut a, 80, 25)?;
            let r = surface(&mut a, owner, 80, 25).bounds;
            let modes = (r.x..r.right())
                .map(|x| b[(x, r.y + 11)].symbol())
                .collect::<String>();
            assert!(modes.contains(language.text("One")), "{modes}");
            action(&mut a, 14)?;
            action(&mut a, 812)?;
            assert!(!page(&mut a, owner, 8));
            // Enter on Shuffle toggles the checkbox, rather than default Play.
            action(&mut a, 10)?;
            support::draw(&mut a, 80, 25)?;
            support::key(&mut a, K::Enter);
            let b = support::draw(&mut a, 80, 25)?;
            let r = surface(&mut a, owner, 80, 25).bounds;
            let modes = (r.x..r.right())
                .map(|x| b[(x, r.y + 11)].symbol())
                .collect::<String>();
            assert!(!modes.contains('X'), "{modes}");
        }
    }
    Ok(())
}

#[cfg(feature = "audio")]
#[test]
fn cue_enter_uses_enabled_player_without_ordinary_music_association() -> io::Result<()> {
    let f = support::Fixture::new("cue-enter")?;
    // Malformed input exercises dispatch and diagnostics without opening audio.
    std::fs::write(f.0.join("album.CUE"), "TRACK 01 AUDIO\nINDEX 01 00:00:00")?;
    let mut a = f.app()?;
    a.config.set_plugin_enabled(MP3_PLAYER, true);
    assert!(!a.config.mp3.play_on_enter);
    a.panels[0].cursor = a.panels[0]
        .entries
        .iter()
        .position(|e| e.name == "album.CUE")
        .unwrap();
    support::draw(&mut a, 80, 25)?;
    support::key(&mut a, K::Enter);
    assert_eq!(a.desktop.active().kind, WindowKind::Plugin(MP3_PLAYER));
    support::finish_mp3_import(&mut a)?;
    let id = a.desktop.active().id;
    // A failed sheet exposes its diagnostic rather than silently staying compact.
    assert_eq!(surface(&mut a, id, 80, 25).bounds.height, 18);
    assert!(text(&support::draw(&mut a, 80, 25)?).contains("Cannot import CUE sheet"));
    Ok(())
}

#[cfg(not(feature = "audio"))]
#[test]
fn cue_without_audio_keeps_the_existing_association_instead_of_intercepting_enter() -> io::Result<()>
{
    let f = support::Fixture::new("cue-without-audio")?;
    std::fs::write(
        f.0.join("album.CUE"),
        "CUE remains available to the text viewer",
    )?;
    std::fs::write(f.0.join("associations.conf"), ".cue=@viewer\n")?;
    let mut a = f.app()?;
    a.config.set_plugin_enabled(MP3_PLAYER, true);
    dn::associations::reload(&mut a);
    support::wait_until(&mut a, std::time::Duration::from_secs(5), |a| {
        !a.associations.busy()
    });
    a.panels[0].cursor = a.panels[0]
        .entries
        .iter()
        .position(|e| e.name == "album.CUE")
        .unwrap();
    support::key(&mut a, K::Enter);
    support::wait_until(&mut a, std::time::Duration::from_secs(5), |a| {
        a.desktop
            .active_viewer()
            .is_some_and(|v| v.contents.is_some())
    });
    assert!(support::text(&mut a, 80, 25)?.contains("CUE remains available"));
    assert!(a
        .desktop
        .document_ids(WindowKind::Plugin(MP3_PLAYER))
        .is_empty());
    Ok(())
}
