//! Bounded background import. Results are applied atomically by the live owner.
use super::{playlist::Track, tags::Tags};
use std::{
    path::PathBuf,
    sync::{atomic::AtomicUsize, Arc},
    time::Instant,
};
#[derive(Default)]
pub(super) struct Progress {
    pub visited: AtomicUsize,
    pub found: AtomicUsize,
}
pub(super) type ImportedTrack = (
    PathBuf,
    Tags,
    Option<std::time::Duration>,
    Option<super::cue::Segment>,
);
#[derive(Default)]
pub(super) struct Result {
    pub tracks: Vec<ImportedTrack>,
    pub errors: usize,
    pub cue_error: Option<String>,
    pub limited: bool,
}
pub(super) struct Pending {
    pub task: Option<crate::task::Task<Result>>,
    pub progress: Arc<Progress>,
    pub wake: Instant,
    pub play: Option<PathBuf>,
    pub visited: usize,
    pub found: usize,
}
impl Pending {
    pub fn tracks(result: Result, next_id: &mut u64) -> impl Iterator<Item = Track> + '_ {
        result
            .tracks
            .into_iter()
            .map(move |(path, tags, duration, segment)| {
                *next_id = next_id.wrapping_add(1);
                Track {
                    id: *next_id,
                    path,
                    tags,
                    duration,
                    segment,
                }
            })
    }
}
#[cfg(all(
    feature = "audio",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
pub(super) fn scan(
    paths: Vec<PathBuf>,
    capacity: usize,
    cancel: &crate::task::Cancellation,
    progress: &Progress,
) -> Result {
    use std::{fs, path::Path, sync::atomic::Ordering};
    const MAX_ENTRIES: usize = 10000;
    const MAX_DEPTH: usize = 64;
    struct Scanner<'a> {
        result: Result,
        capacity: usize,
        entries: usize,
        cancel: &'a crate::task::Cancellation,
        progress: &'a Progress,
    }
    impl Scanner<'_> {
        fn full(&mut self) -> bool {
            if self.result.tracks.len() >= self.capacity {
                self.result.limited = true;
                true
            } else {
                false
            }
        }
        fn visit(&mut self, path: &Path, depth: usize) {
            if self.cancel.cancelled() || self.full() {
                return;
            }
            self.progress.visited.fetch_add(1, Ordering::Relaxed);
            let metadata = match fs::symlink_metadata(path) {
                Ok(m) => m,
                Err(_) => {
                    self.result.errors += 1;
                    return;
                }
            };
            if metadata.is_symlink() {
                return;
            }
            if metadata.is_file() {
                if super::cue::is_sheet(path) {
                    match super::cue::load(path, self.cancel) {
                        Ok(tracks) => {
                            let available = self.capacity.saturating_sub(self.result.tracks.len());
                            self.result.limited |= tracks.len() > available;
                            self.progress
                                .found
                                .fetch_add(tracks.len().min(available), Ordering::Relaxed);
                            self.result
                                .tracks
                                .extend(tracks.into_iter().take(available));
                        }
                        Err(error) => {
                            self.result.errors += 1;
                            self.result.cue_error = Some(error.to_string());
                        }
                    }
                    return;
                }
                if self
                    .result
                    .tracks
                    .iter()
                    .any(|(p, _, _, segment)| p == path && segment.is_some())
                {
                    return;
                }
                if !super::supports_path(path) {
                    return;
                }
                let read = (|| -> std::io::Result<_> {
                    let mut file = crate::filesystem::open_regular(path)?;
                    if !crate::platform_fs::same_identity(&metadata, &file.metadata()?) {
                        return Err(std::io::Error::other("File changed while importing"));
                    }
                    self.cancel.check()?;
                    let info = super::metadata::read(&mut file, self.cancel)?;
                    self.cancel.check()?;
                    let after = file.metadata()?;
                    if !crate::platform_fs::owns(path, &after)
                        || metadata.len() != after.len()
                        || metadata.modified()? != after.modified()?
                    {
                        return Err(std::io::Error::other("File changed while importing"));
                    }
                    Ok((info.tags, info.duration))
                })();
                match read {
                    Ok((tags, duration)) => {
                        self.result.tracks.push((path.into(), tags, duration, None));
                        self.progress.found.fetch_add(1, Ordering::Relaxed);
                    }
                    Err(_) => self.result.errors += 1,
                }
                return;
            }
            if !metadata.is_dir() {
                return;
            }
            if self.entries >= MAX_ENTRIES {
                self.result.limited = true;
                return;
            }
            if depth >= MAX_DEPTH {
                self.result.limited = true;
                return;
            }
            let entries = (|| -> std::io::Result<_> {
                let handle = crate::platform_fs::open_directory(path)?;
                let identity = handle.metadata()?;
                if !crate::platform_fs::same_identity(&metadata, &identity)
                    || !crate::platform_fs::owns(path, &identity)
                {
                    return Err(std::io::Error::other("Directory changed while importing"));
                }
                let entries = fs::read_dir(path)?;
                if !crate::platform_fs::owns(path, &identity) {
                    return Err(std::io::Error::other("Directory changed while importing"));
                }
                Ok((handle, identity, entries))
            })();
            let Ok((_handle, identity, entries)) = entries else {
                self.result.errors += 1;
                return;
            };
            let mut children = Vec::new();
            for entry in entries {
                if self.cancel.cancelled() {
                    return;
                }
                if self.entries >= MAX_ENTRIES {
                    self.result.limited = true;
                    break;
                }
                self.entries += 1;
                match entry {
                    Ok(entry) => children.push(entry.path()),
                    Err(_) => self.result.errors += 1,
                }
            }
            children.sort_by(|a, b| {
                super::cue::is_sheet(b)
                    .cmp(&super::cue::is_sheet(a))
                    .then_with(|| a.cmp(b))
            });
            for child in children {
                if self.cancel.cancelled() || self.result.tracks.len() >= self.capacity {
                    self.result.limited |= self.result.tracks.len() >= self.capacity;
                    break;
                }
                if !crate::platform_fs::owns(path, &identity) {
                    self.result.errors += 1;
                    break;
                }
                self.visit(&child, depth + 1);
            }
        }
    }
    let mut scanner = Scanner {
        result: Result::default(),
        capacity: capacity.min(super::playlist::MAX_ORDER),
        entries: 0,
        cancel,
        progress,
    };
    for path in paths {
        if cancel.cancelled() || scanner.full() {
            break;
        }
        if scanner.entries >= MAX_ENTRIES {
            scanner.result.limited = true;
            break;
        }
        scanner.entries += 1;
        scanner.visit(&path, 0);
    }
    scanner.result
}

#[cfg(all(
    test,
    all(
        feature = "audio",
        any(target_os = "macos", target_os = "linux", target_os = "windows")
    )
))]
mod tests {
    use super::*;
    use std::{
        fs, io,
        sync::atomic::{AtomicU64, Ordering},
    };
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> io::Result<Self> {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "dn-mp3-library-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path)?;
            Ok(Self(path))
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn recursive_import_is_sorted_bounded_and_never_follows_directory_or_file_links(
    ) -> io::Result<()> {
        let f = Fixture::new()?;
        fs::create_dir(f.0.join("album"))?;
        fs::write(f.0.join("album/a.MP3"), b"no tags")?;
        fs::write(f.0.join("z.mp3"), b"no tags")?;
        fs::write(f.0.join("ignore.txt"), b"ignored")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink(&f.0, f.0.join("album/loop"))?;
            symlink(f.0.join("z.mp3"), f.0.join("link.mp3"))?;
        }
        let cancel = crate::task::Cancellation::default();
        let result = scan(vec![f.0.clone()], 64, &cancel, &Progress::default());
        assert_eq!(result.errors, 0);
        assert_eq!(
            result
                .tracks
                .iter()
                .map(|(p, _, _, _)| p.strip_prefix(&f.0).unwrap().to_path_buf())
                .collect::<Vec<_>>(),
            vec![PathBuf::from("album/a.MP3"), PathBuf::from("z.mp3")]
        );
        let result = scan(vec![f.0.clone()], 1, &cancel, &Progress::default());
        assert_eq!(result.tracks.len(), 1);
        assert!(result.limited);
        cancel.cancel();
        assert!(scan(vec![f.0.clone()], 64, &cancel, &Progress::default())
            .tracks
            .is_empty());
        Ok(())
    }
    #[test]
    fn cue_import_is_atomic_bounded_and_resolves_utf8_utf16_and_multiple_files() -> io::Result<()> {
        let f = Fixture::new()?;
        let tone = include_bytes!("../../../tests/fixtures/music/tone.wav");
        fs::write(f.0.join("Ёлка.wav"), tone)?;
        fs::write(f.0.join("second.wav"), tone)?;
        let sheet = f.0.join("album.CUE");
        let text = "PERFORMER \"Ёлка\"\nTITLE \"Альбом\"\nFILE \"Ёлка.wav\" WAVE\nTRACK 01 AUDIO\nTITLE \"Один\"\nINDEX 01 00:00:00\nTRACK 02 AUDIO\nTITLE \"Два\"\nINDEX 01 00:04:00\nFILE second.wav WAVE\nTRACK 03 AUDIO\nINDEX 01 00:00:00";
        for bytes in [
            text.as_bytes().to_vec(),
            b"\xff\xfe"
                .iter()
                .copied()
                .chain(text.encode_utf16().flat_map(u16::to_le_bytes))
                .collect(),
        ] {
            fs::write(&sheet, bytes)?;
            let result = scan(
                vec![sheet.clone()],
                64,
                &Default::default(),
                &Default::default(),
            );
            assert_eq!(result.errors, 0, "{:?}", result.cue_error);
            assert_eq!(result.tracks.len(), 3);
            assert_eq!(result.tracks[0].1.title, "Один");
            assert_eq!(result.tracks[0].1.artist, "Ёлка");
            assert_eq!(result.tracks[0].2, Some(std::time::Duration::from_secs(4)));
            assert_eq!(result.tracks[1].2, Some(std::time::Duration::from_secs(8)));
            assert_eq!(result.tracks[2].2, Some(std::time::Duration::from_secs(12)));
            assert_eq!(
                result.tracks[1].3.as_ref().unwrap().start,
                std::time::Duration::from_secs(4)
            );
            let result = scan(
                vec![sheet.clone()],
                1,
                &Default::default(),
                &Default::default(),
            );
            assert!(result.limited);
            assert_eq!(result.tracks.len(), 1);
        }
        fs::write(&sheet, text)?;
        let result = scan(
            vec![f.0.clone()],
            64,
            &Default::default(),
            &Default::default(),
        );
        assert_eq!(
            result.tracks.len(),
            3,
            "Referenced audio must not also become whole-file tracks"
        );
        for text in [
            text.replace("00:04:00", "00:13:00"),
            text.replace("second.wav", "missing.wav"),
            "FILE \"bad.wav\" WAVE\nTRACK 01 AUDIO".into(),
        ] {
            fs::write(&sheet, text)?;
            let result = scan(
                vec![sheet.clone()],
                64,
                &Default::default(),
                &Default::default(),
            );
            assert_eq!(result.errors, 1);
            assert!(result.tracks.is_empty());
            assert!(result.cue_error.is_some());
        }
        fs::write(&sheet, vec![b'x'; 1024 * 1024 + 1])?;
        assert!(
            scan(vec![sheet], 64, &Default::default(), &Default::default())
                .tracks
                .is_empty()
        );
        assert_eq!(fs::read(f.0.join("Ёлка.wav"))?, tone);
        Ok(())
    }
    #[test]
    fn cue_windows_paths_and_unicode_boms_load_without_platform_specific_assumptions(
    ) -> io::Result<()> {
        let f = Fixture::new()?;
        fs::create_dir(f.0.join("music"))?;
        let wave = include_bytes!("../../../tests/fixtures/music/tone.wav");
        fs::write(f.0.join("music").join("Ёлка.wav"), wave)?;
        let sheet = f.0.join("album.cUe");
        let text = "FILE \"music\\Ёлка.wav\" WAVE\r\nTRACK 01 AUDIO\r\nTITLE \"Ёжик\"\r\nINDEX 01 00:00:00\r\n";
        for bytes in [
            b"\xef\xbb\xbf"
                .iter()
                .copied()
                .chain(text.bytes())
                .collect::<Vec<_>>(),
            b"\xfe\xff"
                .iter()
                .copied()
                .chain(text.encode_utf16().flat_map(u16::to_be_bytes))
                .collect(),
        ] {
            fs::write(&sheet, bytes)?;
            let result = scan(
                vec![sheet.clone()],
                64,
                &Default::default(),
                &Default::default(),
            );
            assert_eq!(result.errors, 0, "{:?}", result.cue_error);
            assert_eq!(result.tracks.len(), 1);
            assert_eq!(result.tracks[0].0, f.0.join("music").join("Ёлка.wav"));
            assert_eq!(result.tracks[0].1.title, "Ёжик");
            assert_eq!(result.tracks[0].2, Some(std::time::Duration::from_secs(12)));
        }
        assert_eq!(fs::read(f.0.join("music").join("Ёлка.wav"))?, wave);
        Ok(())
    }
    #[test]
    fn missing_files_do_not_lose_valid_tracks_or_mutate_sources() -> io::Result<()> {
        let f = Fixture::new()?;
        let path = f.0.join("file.mp3");
        fs::write(&path, b"source")?;
        let result = scan(
            vec![f.0.join("missing.mp3"), path.clone()],
            64,
            &Default::default(),
            &Default::default(),
        );
        assert_eq!(result.errors, 1);
        assert_eq!(result.tracks.len(), 1);
        assert_eq!(fs::read(path)?, b"source");
        Ok(())
    }
    #[test]
    fn entry_and_depth_limits_stop_scanning_without_unbounded_work() -> io::Result<()> {
        let f = Fixture::new()?;
        let plain = f.0.join("plain.txt");
        fs::write(&plain, b"not audio")?;
        let progress = Progress::default();
        let result = scan(vec![plain; 10001], 64, &Default::default(), &progress);
        assert!(result.limited);
        assert!(result.tracks.is_empty());
        assert_eq!(progress.visited.load(Ordering::Relaxed), 10000);
        let mut deep = f.0.clone();
        for _ in 0..65 {
            deep.push("n");
        }
        fs::create_dir_all(&deep)?;
        fs::write(deep.join("too-deep.mp3"), b"not read")?;
        let result = scan(
            vec![f.0.clone()],
            64,
            &Default::default(),
            &Progress::default(),
        );
        assert!(result.limited);
        assert!(result.tracks.is_empty());
        Ok(())
    }
    #[test]
    fn duration_probe_handles_real_audio_oversized_tags_and_truncation_without_writes(
    ) -> io::Result<()> {
        let f = Fixture::new()?;
        let tone = include_bytes!("../../../tests/fixtures/mp3/tone.mp3");
        let path = f.0.join("duration.mp3");
        let mut tagged = b"ID3\x04\0\0\0\x40\0\x01".to_vec(); // Above the 1 MiB tag limit.
        tagged.resize(11 + 1024 * 1024, 0);
        tagged.extend(tone);
        for data in [tone.to_vec(), tagged] {
            fs::write(&path, &data)?;
            let result = scan(
                vec![path.clone()],
                64,
                &Default::default(),
                &Default::default(),
            );
            assert_eq!(result.errors, 0);
            assert!(result.tracks[0].2.is_some_and(|d| d.as_secs() >= 11));
            assert_eq!(fs::read(&path)?, data);
        }
        fs::write(&path, &tone[..tone.len() - 1])?;
        let result = scan(vec![path], 64, &Default::default(), &Default::default());
        assert!(result.tracks[0].2.is_none());
        Ok(())
    }
}
