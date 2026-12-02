//! Session-only, opt-in-by-opening-About release lookup. Never downloads software.
#[derive(Default)]
pub(crate) struct State {
    started: bool,
    pending: Option<crate::task::Task<Option<String>>>,
    latest: Option<String>,
}
pub(crate) const RELEASE_URL: &str =
    "https://github.com/deemoun/Directory-Navigator/releases/latest";
const URL: &str = "https://api.github.com/repos/deemoun/Directory-Navigator/releases/latest";
fn version(text: &str) -> Option<[u64; 3]> {
    let text = text.strip_prefix('v').unwrap_or(text);
    let parts: Vec<_> = text.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let mut result = [0; 3];
    for (slot, part) in result.iter_mut().zip(parts) {
        if part.is_empty()
            || !part.bytes().all(|c| c.is_ascii_digit())
            || (part.len() > 1 && part.starts_with('0'))
        {
            return None;
        }
        *slot = part.parse().ok()?;
    }
    Some(result)
}
fn newer(body: &[u8], installed: &str) -> Option<String> {
    if body.len() > 128 * 1024 {
        return None;
    }
    let json: serde_json::Value = serde_json::from_slice(body).ok()?;
    if json.get("draft")?.as_bool()? || json.get("prerelease")?.as_bool()? {
        return None;
    }
    let tag = json.get("tag_name")?.as_str()?;
    let remote = version(tag)?;
    let base = installed.split(['-', '+']).next()?;
    let local = version(base)?;
    (remote > local || (remote == local && installed.split('+').next()?.contains('-')))
        .then(|| tag.trim_start_matches('v').to_owned())
}
fn fetch(cancel: crate::task::Cancellation) -> Option<String> {
    cancel.check().ok()?;
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(5)))
        .max_redirects(0)
        .build()
        .into();
    let mut reply = agent
        .get(URL)
        .header(
            "User-Agent",
            concat!("Directory-Navigator/", env!("CARGO_PKG_VERSION")),
        )
        .header("Accept", "application/vnd.github+json")
        .call()
        .ok()?;
    if reply.status().as_u16() != 200 {
        return None;
    }
    let body = reply
        .body_mut()
        .with_config()
        .limit(128 * 1024)
        .read_to_vec()
        .ok()?;
    cancel.check().ok()?;
    newer(&body, crate::DISPLAY_VERSION)
}
impl State {
    pub(crate) fn start(&mut self) {
        if !self.started {
            self.started = true;
            self.pending = crate::task::Task::spawn("dn-release-check", fetch).ok();
        }
    }
    pub(crate) fn notice(&self, language: crate::localization::Language) -> Option<String> {
        self.latest
            .as_ref()
            .map(|version| format!("{}: {version} (U)", language.text("Update available")))
    }
}
pub(crate) fn decorate(
    state: &State,
    language: crate::localization::Language,
    dialog: &mut crate::dialog::Dialog,
) -> bool {
    if !dialog.is_about() {
        return false;
    }
    let Some(notice) = state.notice(language) else {
        return false;
    };
    if dialog.message.starts_with(&notice) {
        return false;
    }
    dialog.message = format!("{notice}\n{}", dialog.message);
    true
}
pub(crate) fn open_release(app: &mut crate::app::App) {
    if !app
        .last_dialog()
        .is_some_and(crate::dialog::Dialog::is_about)
        || app.update_check.latest.is_none()
    {
        return;
    }
    if let Err(error) = app.launcher.request_with(
        app.active,
        RELEASE_URL.into(),
        crate::launcher::launch_release,
    ) {
        app.error(error.to_string());
    }
}
pub(crate) fn poll(app: &mut crate::app::App) -> bool {
    if let Some(Ok(latest)) = crate::task::take_reply(&mut app.update_check.pending) {
        app.update_check.latest = latest;
        let language = app.config.language;
        let notice = app.update_check.notice(language);
        if let (Some(notice), Some(dialog)) = (notice, app.last_dialog_mut()) {
            if dialog.is_about() && !dialog.message.starts_with(&notice) {
                dialog.message = format!("{notice}\n{}", dialog.message);
                return true;
            }
        }
    }
    false
}
#[cfg(test)]
mod tests {
    use super::*;
    fn body(tag: &str) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({"draft":false,"prerelease":false,"tag_name":tag}))
            .unwrap()
    }
    #[test]
    fn stable_comparison_is_numeric_and_strict() {
        assert_eq!(newer(&body("v1.1.20"), "1.1.19"), Some("1.1.20".into()));
        assert_eq!(newer(&body("1.10.0"), "1.9.9"), Some("1.10.0".into()));
        assert!(newer(&body("1.1.19"), "1.1.19").is_none());
        assert!(newer(&body("1.1.18"), "1.1.19").is_none());
        assert!(newer(&body("1.1.19"), "1.1.19-rc.1").is_some());
        for tag in [
            "1.2.0-beta",
            "1.2",
            "01.2.0",
            "1.2.3\n",
            "1.2.3;bad",
            "v999999999999999999999.0.0",
        ] {
            assert!(newer(&body(tag), "1.1.19").is_none());
        }
        for data in [
            b"{}".as_slice(),
            b"invalid",
            b"{\"draft\":true,\"prerelease\":false,\"tag_name\":\"2.0.0\"}",
            b"{\"draft\":false,\"prerelease\":true,\"tag_name\":\"2.0.0\"}",
        ] {
            assert!(newer(data, "1.1.19").is_none());
        }
        assert!(newer(&vec![b' '; 128 * 1024 + 1], "1.1.19").is_none());
    }
    #[test]
    fn notice_fits_about_in_both_languages_and_layout_is_immutable() {
        let state = State {
            latest: Some("1.2.0".into()),
            ..Default::default()
        };
        for language in [
            crate::localization::Language::English,
            crate::localization::Language::Russian,
        ] {
            let mut dialog = crate::dialog::Dialog {
                title: crate::dialog::ABOUT_TITLE,
                message: "Directory Navigator\nVersion 1.1.19\nAuthor\nEnter / Esc: close".into(),
            };
            decorate(&state, language, &mut dialog);
            let notice = state.notice(language).unwrap();
            for width in [80, 120] {
                let area = crate::presentation::layout::Rect::new(0, 0, width, 25);
                let first = crate::layout::dialog_layout(area, &dialog, language);
                assert!(first
                    .lines
                    .iter()
                    .take(first.visible)
                    .any(|line| line == &notice));
                for _ in 0..3 {
                    let next = crate::layout::dialog_layout(area, &dialog, language);
                    assert_eq!(first.rect, next.rect);
                    assert_eq!(first.lines, next.lines);
                }
            }
        }
    }
    #[test]
    fn cached_notice_is_localized_about_only_and_idempotent() {
        let state = State {
            latest: Some("1.2.0".into()),
            ..Default::default()
        };
        let mut dialog = crate::dialog::Dialog {
            title: crate::dialog::ABOUT_TITLE,
            message: "original".into(),
        };
        assert!(decorate(
            &state,
            crate::localization::Language::Russian,
            &mut dialog
        ));
        assert!(dialog.message.starts_with("Доступно обновление: 1.2.0"));
        assert!(!decorate(
            &state,
            crate::localization::Language::Russian,
            &mut dialog
        ));
        dialog.title = " Error ";
        assert!(!decorate(
            &state,
            crate::localization::Language::English,
            &mut dialog
        ));
        assert!(State::default()
            .notice(crate::localization::Language::English)
            .is_none());
    }
}
