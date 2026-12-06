//! The only bridge between App and plugin callbacks.
use super::*;
use crate::{app::App, desktop::WindowKind, focus::Focus, painting::Frame};
pub(crate) fn active(app: &App) -> Option<Binding> {
    if !crate::eligibility::Gate::new(app).frame(None) {
        return None;
    }
    if let Some(m) = app.modal_top() {
        return app
            .modals
            .plugin_dialog()
            .filter(|id| app.config.plugin_enabled(*id))
            .and_then(|id| app.desktop.plugins.binding(id))
            .filter(|b| {
                b.owner == Owner::Modal(m.id) && crate::eligibility::Gate::new(app).modal(m)
            });
    }
    if let WindowKind::Plugin(id) = app.desktop.active().kind {
        if !app.config.plugin_enabled(id) {
            return None;
        }
        return app.desktop.plugins.binding(id).filter(|b| {
            b.owner == Owner::Document(app.desktop.active().id)
                && crate::eligibility::Gate::new(app).document(app.desktop.active().id, None)
        });
    }
    None
}
fn alive(app: &App, b: Binding) -> bool {
    app.config.plugin_enabled(b.plugin)
        && app.desktop.plugins.binding(b.plugin) == Some(b)
        && match b.owner {
            Owner::Modal(id) => {
                app.modals.plugin_dialog() == Some(b.plugin)
                    && app.modal_infos().iter().any(|m| m.id == id)
            }
            Owner::Document(id) => {
                crate::eligibility::Gate::new(app).live(crate::modals::ModalOwner::Document(id))
            }
        }
}
pub(crate) fn context(app: &App, b: Binding, area: Rect, now: Instant) -> Option<Context> {
    if !alive(app, b) {
        return None;
    }
    let scope = match b.owner {
        Owner::Modal(id) => ControlScope::Modal {
            info: *app.modal_infos().iter().find(|m| m.id == id)?,
            revision: app.layout_revision,
        },
        Owner::Document(window) => ControlScope::Document {
            window,
            revision: app.layout_revision,
        },
    };
    Some(Context {
        binding: b,
        scope,
        area,
        language: app.config.language,
        palette: app.config.palette,
        active: active(app) == Some(b)
            && !app.output_visible
            && !app.screensaver.active
            && app.utilities.size.0 >= 80
            && app.utilities.size.1 >= 25
            && !app.desktop.native().manipulating(),
        now,
        storage: app.config_store.path().ok().map(PathBuf::from),
        mp3: app.config.mp3,
        dos: app.config.dos.clone(),
        dos_status: app.dos.view.clone(),
        video_preferences: app.config.video.clone(),
        video: if b.plugin == VIDEO_MERGE {
            app.video.view.clone()
        } else {
            Default::default()
        },
        acoustic: app.acoustic.view.clone(),
        cache_locations: if b.plugin == CACHE_LOCATIONS {
            app.cache_locations.view.clone()
        } else {
            Default::default()
        },
        notes: if b.plugin == NOTE_TRAINER {
            app.notes.view.clone()
        } else {
            Default::default()
        },
        bluetooth: app.bluetooth.view.clone(),
        nearby: if b.plugin == NEARBY_TRANSFERS {
            app.peer.view.clone()
        } else {
            Default::default()
        },
    })
}
pub(crate) fn open(app: &mut App, id: PluginId) {
    if !app.config.plugin_enabled(id) {
        app.notice = "Plugin is disabled. Enable it in Options > Configuration > Plugins.".into();
        return;
    }

    let Some(e) = app.desktop.plugins.entries.get(&id) else {
        return;
    };
    let definition = e.tool.definition();
    let opening = OpenContext {
        job: app.blocking_operation(),
        blocking: crate::windowing::blocked(app),
        viewer: app.desktop.active().kind == WindowKind::Viewer,
    };
    // A tool cannot bypass the workspace's blocking-modal rule.
    if opening.blocking || !e.tool.can_open(&opening) {
        return;
    }
    crate::menu::close(app);
    app.modals.set_quick_search(None);
    if let Some(b) = app.desktop.plugins.binding(id).filter(|b| alive(app, *b)) {
        if let Owner::Document(w) = b.owner {
            crate::windowing::activate(app, w);
        }
        return;
    }
    // Capture marks before installing/activating the document. Utilities opens
    // an empty tool without marks; File's explicit action also passes the cursor.
    let video_sources = (id == VIDEO_MERGE).then(|| {
        let panel = &app.panels[app.active];
        let sources = if panel.selected.is_empty() {
            Vec::new()
        } else {
            panel.targets()
        };
        (sources, panel.path.clone())
    });
    let owner = match definition.presentation {
        Presentation::Dialog => {
            app.modals.set_plugin_dialog(Some(id));
            let m = app
                .modals
                .infos()
                .filter(|m| m.focus == Focus::Plugin)
                .last()
                .unwrap();
            Owner::Modal(m.id)
        }
        Presentation::Document => match app.install_document(|desktop| desktop.open_plugin(id)) {
            Ok(w) => Owner::Document(w),
            Err(e) => {
                app.error(e.to_string());
                return;
            }
        },
    };
    let b = Binding { plugin: id, owner };
    app.desktop.plugins.bind(b);
    if id == BLUETOOTH_TRANSFERS {
        crate::bluetooth::opened(app, b);
    }
    if id == VIDEO_MERGE {
        crate::video::opened(app);
    }
    if id == CACHE_LOCATIONS {
        crate::cache_locations::opened(app, b);
    }
    if id == NOTE_TRAINER {
        crate::notes::opened(app);
    }
    if id == ACOUSTIC_TRANSFERS {
        crate::acoustic::opened(app);
    }
    if let Some(ctx) = context(
        app,
        b,
        crate::turbo::dialog_spec::input_area(app),
        Instant::now(),
    ) {
        app.desktop
            .plugins
            .entries
            .get_mut(&id)
            .unwrap()
            .tool
            .open(&ctx);
    }
    if id == DOS_LAUNCHER && !app.panels[app.active].is_virtual() {
        dispatch(
            app,
            b,
            Event::DosDirectory(app.panels[app.active].path.clone()),
        );
    }
    if id == ACOUSTIC_TRANSFERS && !app.panels[app.active].is_virtual() {
        dispatch(
            app,
            b,
            Event::AcousticDirectory(app.panels[app.active].path.clone()),
        );
    }
    if let Some((sources, base)) = video_sources {
        dispatch(app, b, Event::VideoSources { sources, base });
    }
    if id == NEARBY_TRANSFERS {
        crate::peer::opened(app, b);
        if let Some(path) = crate::peer::base(app) {
            dispatch(app, b, Event::NearbyDirectory(path));
        }
    }
    if id == APK_WORKSHOP {
        let panel = &app.panels[app.active];
        let path = (!panel.is_virtual() && !panel.loading)
            .then(|| panel.entries.get(panel.cursor))
            .flatten()
            .filter(|e| {
                !e.directory
                    && !e.symlink
                    && e.path
                        .extension()
                        .is_some_and(|s| s.eq_ignore_ascii_case("apk"))
            })
            .map(|e| e.path.clone());
        let base = panel.path.clone();
        let destination = (!app.panels[1 - app.active].is_virtual())
            .then(|| app.panels[1 - app.active].path.clone());
        dispatch(
            app,
            b,
            Event::ApkContext {
                base,
                destination,
                path,
            },
        );
    }
}
/// Feedback and dispatch must agree on which keys use shared controls.
pub(crate) fn uses_controls(app: &App, key: KeyEvent) -> bool {
    active(app).is_none_or(|b| {
        app.desktop.plugins.entries[&b.plugin]
            .tool
            .uses_controls(key)
    })
}

pub(crate) fn dispatch(app: &mut App, b: Binding, event: Event<'_>) {
    if active(app) != Some(b) {
        return;
    }
    let Some(ctx) = context(
        app,
        b,
        crate::turbo::dialog_spec::input_area(app),
        Instant::now(),
    ) else {
        return;
    };
    if let Event::Key(key) = event {
        if uses_controls(app, key) {
            let tool = &app.desktop.plugins.entries[&b.plugin].tool;
            let proposal = tool.controls(&ctx).key(key);
            if let Some(p) = proposal {
                p.deliver(app, |app, focus, target| {
                    let tool = &mut app.desktop.plugins.entries.get_mut(&b.plugin).unwrap().tool;
                    let mut effects = tool.event(Event::Focus(focus), &ctx);
                    if let Some(Target::Plugin(id, a)) =
                        target.filter(|t| matches!(t,Target::Plugin(id,_) if *id==b.plugin))
                    {
                        let _ = id;
                        effects.extend(tool.event(Event::Action(a), &ctx));
                    }
                    apply(app, b, effects);
                });
                return;
            }
        }
    }
    let effects = app
        .desktop
        .plugins
        .entries
        .get_mut(&b.plugin)
        .unwrap()
        .tool
        .event(event, &ctx);
    apply(app, b, effects);
}
fn apply(app: &mut App, b: Binding, effects: Vec<Effect>) {
    for effect in effects {
        if !alive(app, b) {
            break;
        }
        // Background tools may retire themselves, but interactive services belong
        // to the foreground presentation and cannot steal its focus/clipboard.
        if !matches!(&effect, Effect::Close) && active(app) != Some(b) {
            continue;
        }
        match effect {
            Effect::Bluetooth { generation, action } if b.plugin == BLUETOOTH_TRANSFERS => {
                crate::bluetooth::action(app, b, generation, action)
            }
            Effect::Bluetooth { .. } => (),
            Effect::Video { generation, action } if b.plugin == VIDEO_MERGE => {
                crate::video::action(app, b, generation, action)
            }
            Effect::Video { .. } => (),
            Effect::DosSetup(preferences) => crate::dos::setup(app, b, preferences),
            Effect::WindowsBoot { preferences, boot } => {
                crate::dos::windows::request(app, b, preferences, boot)
            }
            Effect::DosCheck(preferences) => crate::dos::check(app, b, preferences),
            Effect::WindowsImagesSave {
                expected,
                current,
                images,
            } => crate::dos::windows::save_images(app, b, expected, current, images),
            Effect::DosMountTree { generation, base } => {
                crate::dos::mount::pick_folder(app, b, generation, base)
            }
            Effect::DosDiscover => crate::dos::discover_emulators(app, b),
            Effect::DosStop => crate::dos::stop(app, b),
            Effect::CacheLocations { generation, action } => {
                crate::cache_locations::action(app, b, generation, action)
            }
            Effect::Notes { generation, action } => {
                crate::notes::action(app, b, generation, action);
            }
            Effect::Acoustic { generation, action } => {
                crate::acoustic::action(app, b, generation, action)
            }
            Effect::RemoteTerminal(profile) => {
                if b.plugin != REMOTE_CONNECTIONS {
                    continue;
                }
                if let Err(e) = crate::network::terminal(app, profile) {
                    app.error(e.to_string());
                }
            }
            Effect::RemoteReconnected { connection, target } => {
                if b.plugin != REMOTE_CONNECTIONS {
                    continue;
                }
                let result = crate::network::reconnected(app, target, connection);
                app.modals.set_plugin_dialog(None);
                app.sync_modals();
                if let Err(e) = result {
                    app.error(e.to_string());
                }
            }
            Effect::RemoteConnected(connection) => {
                if b.plugin != REMOTE_CONNECTIONS {
                    continue;
                }
                app.modals.set_plugin_dialog(None);
                app.sync_modals();
                if let Err(e) =
                    app.panels[app.active].open_remote(connection, app.config.show_hidden)
                {
                    app.error(e.to_string());
                }
                crate::windowing::activate(app, crate::desktop::WindowId::MANAGER);
            }
            Effect::ApkPreview {
                label,
                data,
                unicode,
            } if b.plugin == APK_WORKSHOP => {
                if data.len() <= 8 * 1024 * 1024 {
                    let contents = if unicode {
                        let Ok(text) = std::str::from_utf8(&data) else {
                            continue;
                        };
                        crate::viewer::text_contents(text)
                    } else {
                        crate::viewer::from_bytes(data, crate::viewer::ViewMode::Auto)
                    };
                    let markdown = crate::markdown::is_path(std::path::Path::new(&label));
                    app.show_viewer(crate::viewer::Viewer::from_archive_contents(
                        label.into(),
                        contents,
                        markdown,
                    ));
                }
            }
            Effect::ApkEdit(path) if b.plugin == APK_WORKSHOP => {
                crate::editor::open_path(app, path)
            }
            Effect::ApkDirectory(path) if b.plugin == APK_WORKSHOP => {
                if crate::archive::extract::Destination::capture(&path)
                    .and_then(|_| std::fs::read_dir(&path).map(|_| ()))
                    .is_ok()
                {
                    crate::windowing::activate(app, crate::desktop::WindowId::MANAGER);
                    app.panels[app.active].go_to(path, app.config.show_hidden);
                } else {
                    app.error("Cannot open APK working directory");
                }
            }
            Effect::ApkExtract {
                selection,
                destination,
            } if b.plugin == APK_WORKSHOP => {
                if let Err(e) = crate::transfers::submit_extraction(
                    app,
                    selection,
                    destination,
                    Default::default(),
                    None,
                ) {
                    app.error(e);
                }
            }
            Effect::ApkPreview { .. }
            | Effect::ApkEdit(_)
            | Effect::ApkDirectory(_)
            | Effect::ApkExtract { .. } => {}
            Effect::Close => match b.owner {
                Owner::Modal(_) => {
                    app.modals.set_plugin_dialog(None);
                    app.sync_modals();
                }
                Owner::Document(w) => {
                    app.retire_document(w);
                }
            },
            Effect::RequestMusicFile { play } => {
                if b.plugin != MP3_PLAYER || !crate::plugins::music_playback_available() {
                    continue;
                }
                dispatch(
                    app,
                    b,
                    Event::MusicPicker {
                        base: app.panels[app.active].path.clone(),
                        hidden: app.config.show_hidden,
                        play,
                    },
                );
            }
            Effect::Mp3Setup {
                seek_seconds,
                default_volume,
            } => {
                let prefs = crate::config::Mp3Preferences {
                    seek_seconds,
                    default_volume,
                    ..app.config.mp3
                };
                if b.plugin == MP3_PLAYER
                    && crate::plugins::music_playback_available()
                    && prefs.valid()
                {
                    app.config.mp3 = prefs;
                }
            }
            Effect::Nearby(action) if b.plugin == NEARBY_TRANSFERS => {
                crate::peer::action(app, b, action)
            }
            Effect::Nearby(_) => {}
            Effect::PasteText(token) => crate::clipboard::paste_plugin(app, b, token),
            Effect::CopyTextOwned { text, serial } => {
                crate::clipboard::copy_plugin(app, b, serial, text)
            }
            Effect::CopyText(text) => crate::clipboard::copy(app, text),
            Effect::Help { title, text } => app.push_dialog(crate::dialog::Dialog {
                title,
                message: text,
            }),
        }
    }
}
/// Route native close through a tool’s ordinary owned confirmation controls.
pub(crate) fn request_close(app: &mut App, window: crate::desktop::WindowId) -> bool {
    let Some(binding) = app
        .desktop
        .plugins
        .bound()
        .into_iter()
        .find(|b| b.owner == Owner::Document(window))
    else {
        return false;
    };
    let Some(action) = app
        .desktop
        .plugins
        .entries
        .get(&binding.plugin)
        .and_then(|e| e.tool.close_action())
    else {
        return false;
    };
    dispatch(app, binding, Event::Action(action));
    true
}
/// Route plugin presentation toggles through the same owned action path as controls.
pub(crate) fn zoom(app: &mut App, surface: crate::windowing::geometry::SurfaceId) -> bool {
    let crate::windowing::geometry::SurfaceKey::Document(window) = surface.key else {
        return false;
    };
    if crate::eligibility::Gate::new(app)
        .surface(surface)
        .is_none()
    {
        return false;
    }
    let Some(binding) = active(app).filter(|b| b.owner == Owner::Document(window)) else {
        return false;
    };
    let Some(action) = app
        .desktop
        .plugins
        .entries
        .get(&binding.plugin)
        .and_then(|e| e.tool.zoom_action())
    else {
        return false;
    };
    dispatch(app, binding, Event::Action(action));
    true
}
pub(crate) fn controls(app: &App, area: Rect) -> Option<DialogSpec<'_>> {
    let b = active(app)?;
    let ctx = context(app, b, area, app.desktop.plugins.now)?;
    Some(
        app.desktop
            .plugins
            .entries
            .get(&b.plugin)?
            .tool
            .controls(&ctx),
    )
}
pub(crate) fn draw(frame: &mut impl Frame, app: &App, area: Rect, b: Binding) {
    let Some(ctx) = context(app, b, area, app.desktop.plugins.now) else {
        return;
    };
    let Some(e) = app.desktop.plugins.entries.get(&b.plugin) else {
        return;
    };
    match e.tool.view(&ctx) {
        View::Layers(layers) => {
            for layer in layers {
                let mut isolated = crate::painting::NativeFrame::new(area, app.config.palette);
                isolated.compose(layer.scene);
                if let Some(controls) = layer.controls {
                    controls.append(&mut isolated);
                }
                let mut scene = isolated.finish();
                if !layer.interactive {
                    scene.regions.clear();
                    scene.cursor = None;
                }
                let key = if layer.id == 0 {
                    match b.owner {
                        Owner::Document(id) => crate::windowing::geometry::SurfaceKey::Document(id),
                        Owner::Modal(id) => crate::windowing::geometry::SurfaceKey::Modal(id),
                    }
                } else {
                    match b.owner {
                        Owner::Document(id) => {
                            crate::windowing::geometry::SurfaceKey::Page(id, layer.id)
                        }
                        Owner::Modal(_) => continue,
                    }
                };
                if let Some(surface) = app.desktop.native().surface(key) {
                    crate::windowing::workspace::move_plugin_scene(&mut scene, surface);
                    crate::windowing::workspace::occlude(frame, surface.bounds);
                }
                frame.compose(scene);
            }
        }
        View::Dialog(mut s) => {
            if let Owner::Document(id) = b.owner {
                s.place_document_windows(id, &app.desktop.native());
            }
            (*s).paint(frame, app);
            if let Owner::Document(id) = b.owner {
                if let Some(surface) = app
                    .desktop
                    .native()
                    .surface(crate::windowing::geometry::SurfaceKey::Document(id))
                {
                    let mut chrome =
                        crate::painting::NativeFrame::new(area, app.config.palette).finish();
                    crate::windowing::workspace::chrome(&mut chrome, surface);
                    // The dialog already paints its frame; publish its native
                    // title targets without changing its contents or cursor.
                    frame.regions().extend(chrome.regions);
                }
            }
        }
    }
}
pub(crate) fn poll(app: &mut App, now: Instant) -> bool {
    let mut changed = update_activity(app, now);
    for b in app.desktop.plugins.bound() {
        let Some(ctx) = context(app, b, crate::turbo::dialog_spec::input_area(app), now) else {
            app.desktop.plugins.retire(b);
            continue;
        };
        let tool = &mut app.desktop.plugins.entries.get_mut(&b.plugin).unwrap().tool;
        if tool.next_wake(now) == Some(Duration::ZERO) {
            let effects = tool.event(Event::Tick, &ctx);
            apply(app, b, effects);
            changed = true;
        }
    }
    changed
}
/// Preparation delivers activity transitions before the immutable frame is built.
pub(crate) fn update_activity(app: &mut App, now: Instant) -> bool {
    app.desktop.plugins.now = now;
    let mut changed = false;
    for b in app.desktop.plugins.bound() {
        let Some(ctx) = context(app, b, crate::turbo::dialog_spec::input_area(app), now) else {
            continue;
        };
        let entry = app.desktop.plugins.entries.get_mut(&b.plugin).unwrap();
        entry.tool.prepare(&ctx);
        if entry.active != Some(ctx.active) {
            entry.active = Some(ctx.active);
            let mut effects = entry.tool.event(Event::Activity(ctx.active), &ctx);
            // Losing activity includes blocking pages, output handoff and an
            // unprepared/small viewport, not just selection of another owner.
            if !ctx.active {
                effects.retain(|e| matches!(e, Effect::Close));
            }
            apply(app, b, effects);
            changed = true;
        }
    }
    changed
}
pub(crate) fn next_wake(app: &App, now: Instant) -> Option<Duration> {
    app.desktop
        .plugins
        .entries
        .values()
        .filter(|e| e.binding.is_some())
        .filter_map(|e| e.tool.next_wake(now))
        .min()
}
pub(crate) fn key(app: &mut App, key: KeyEvent) {
    if let Some(b) = active(app) {
        dispatch(app, b, Event::Key(key));
    }
}
pub(crate) fn paste(app: &mut App, text: &str) {
    if let Some(b) = active(app) {
        dispatch(app, b, Event::Paste(text));
    }
}
pub(crate) fn native_pointer_input(app: &App) -> bool {
    active(app).is_some_and(|b| {
        app.desktop.plugins.entries[&b.plugin]
            .tool
            .native_input_page()
            .is_some()
    })
}
pub(crate) fn mouse(app: &mut App, mut event: MouseEvent, target: Option<Target>) {
    if let Some(b) = active(app) {
        if let (Owner::Document(owner), Some(page)) = (
            b.owner,
            app.desktop.plugins.entries[&b.plugin]
                .tool
                .native_input_page(),
        ) {
            if let Some(surface) = app
                .desktop
                .native()
                .surface(crate::windowing::geometry::SurfaceKey::Page(owner, page))
            {
                event.column = (i32::from(event.column) + i32::from(surface.default.x)
                    - i32::from(surface.bounds.x))
                .clamp(0, u16::MAX as i32) as u16;
                event.row = (i32::from(event.row) + i32::from(surface.default.y)
                    - i32::from(surface.bounds.y))
                .clamp(0, u16::MAX as i32) as u16;
            }
        }
        let a = match target {
            Some(Target::Plugin(id, a)) if id == b.plugin => Some(a),
            _ => None,
        };
        dispatch(app, b, Event::Mouse(event, a));
    }
}

pub(crate) fn reconcile(app: &mut App) {
    for b in app.desktop.plugins.bound() {
        if !alive(app, b) {
            app.desktop.plugins.retire(b);
        }
    }
}

/// Apply only committed preferences; disabling closes the presentation but retains
/// the module's session state (including pending score records).
pub(crate) fn apply_enabled(app: &mut App) {
    for b in app.desktop.plugins.bound() {
        if !app.config.plugin_enabled(b.plugin) {
            match b.owner {
                Owner::Document(id) => {
                    app.retire_document(id);
                }
                Owner::Modal(_) => {
                    if app.modals.plugin_dialog() == Some(b.plugin) {
                        app.modals.set_plugin_dialog(None);
                    }
                }
            }
        }
    }
    app.sync_modals();
}

pub(crate) fn window_definitions(
    app: &App,
    area: Rect,
) -> Vec<crate::windowing::geometry::Definition> {
    use crate::windowing::geometry::{Definition, SurfaceKey};
    let mut result = Vec::new();
    for b in app.desktop.plugins.bound() {
        if let Some(ctx) = context(app, b, area, app.desktop.plugins.now) {
            if let Some(entry) = app.desktop.plugins.entries.get(&b.plugin) {
                let mut windows = entry.tool.windows(&ctx);
                if let View::Dialog(spec) = entry.tool.view(&ctx) {
                    windows.extend(spec.windows(area).into_iter().map(|(id, parent, bounds)| {
                        LocalWindow {
                            id,
                            parent,
                            bounds,
                            caps: crate::windowing::geometry::Capabilities::fixed(
                                bounds.width,
                                bounds.height,
                            ),
                        }
                    }));
                }
                for window in windows {
                    let key = match (b.owner, window.id) {
                        (Owner::Document(id), 0) => SurfaceKey::Document(id),
                        (Owner::Document(id), local) => SurfaceKey::Page(id, local),
                        (Owner::Modal(id), 0) => SurfaceKey::Modal(id),
                        (Owner::Modal(id), local) => SurfaceKey::ModalPage(id, local),
                    };
                    let parent = window.parent.map(|local| match b.owner {
                        Owner::Document(id) if local == 0 => SurfaceKey::Document(id),
                        Owner::Document(id) => SurfaceKey::Page(id, local),
                        Owner::Modal(id) if local == 0 => SurfaceKey::Modal(id),
                        Owner::Modal(id) => SurfaceKey::ModalPage(id, local),
                    });
                    result.push(Definition {
                        key,
                        bounds: window.bounds,
                        caps: window.caps,
                        maximized: false,
                        title_row: 0,
                        parent,
                    });
                }
            }
        }
    }
    result
}

/// Capture files/folders at command time; the player filters in its I/O task.
fn panel_paths(app: &App) -> Vec<PathBuf> {
    app.panels[app.active].targets()
}
pub(crate) fn add_mp3(app: &mut App) {
    if !crate::archive::require_native(app) {
        return;
    }
    if !crate::plugins::music_playback_available() || crate::windowing::blocked(app) {
        return;
    }
    let paths = panel_paths(app);
    open(app, MP3_PLAYER);
    if let Some(b) = active(app).filter(|b| b.plugin == MP3_PLAYER) {
        dispatch(app, b, Event::PanelPaths(paths));
    }
}

/// Enter captures a single native regular file, independently of panel marks.
pub(crate) fn play_mp3(app: &mut App, path: PathBuf) -> bool {
    if !crate::plugins::music_playback_available()
        || (!app.config.mp3.play_on_enter
            && !path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("cue")))
        || !app.config.plugin_enabled(MP3_PLAYER)
        || !mp3_player::supports_path(&path)
    {
        return false;
    }
    open(app, MP3_PLAYER);
    if let Some(b) = active(app).filter(|b| b.plugin == MP3_PLAYER) {
        dispatch(app, b, Event::PlayMp3(path));
    }
    true
}

/// APK association receives only a captured native regular file, never an archive label.
pub(crate) fn open_apk(app: &mut App, path: PathBuf) -> bool {
    if !app.config.plugin_enabled(APK_WORKSHOP)
        || !path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("apk"))
    {
        return false;
    }
    let already_open = app.desktop.plugins.binding(APK_WORKSHOP).is_some();
    open(app, APK_WORKSHOP);
    if let Some(b) = active(app).filter(|b| b.plugin == APK_WORKSHOP && already_open) {
        dispatch(app, b, Event::OpenApk(path));
    }
    true
}

pub(crate) fn clipboard_token(app: &App, b: Binding) -> Option<super::ClipboardToken> {
    if active(app) != Some(b) {
        return None;
    }
    app.desktop
        .plugins
        .entries
        .get(&b.plugin)
        .filter(|entry| entry.binding == Some(b))?
        .tool
        .clipboard_token()
}

/// Copy completion updates only the live owner, including an inactive preview.
pub(crate) fn clipboard_copied(app: &mut App, b: Binding, serial: u64, message: String) {
    let Some(ctx) = context(
        app,
        b,
        crate::turbo::dialog_spec::input_area(app),
        Instant::now(),
    ) else {
        return;
    };
    if let Some(entry) = app.desktop.plugins.entries.get_mut(&b.plugin) {
        let _ = entry
            .tool
            .event(Event::ClipboardCopied { serial, message }, &ctx);
    }
}
