//! Bounded local CUE playlists. INDEX 01 defines each playable track boundary.
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Segment {
    pub sheet: PathBuf,
    pub start: Duration,
    pub end: Option<Duration>,
}
pub(super) fn is_sheet(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("cue"))
}
#[cfg(all(
    feature = "audio",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod reader {
    use super::super::{import::ImportedTrack, tags::Tags};
    use super::*;
    use std::{
        collections::HashMap,
        io::{self, Read},
    };
    const MAX_BYTES: u64 = 1024 * 1024;
    fn invalid(message: &str) -> io::Error {
        io::Error::new(io::ErrorKind::InvalidData, message)
    }
    #[derive(Default)]
    struct Entry {
        file: PathBuf,
        title: String,
        artist: String,
        start: Option<Duration>,
    }
    fn value(s: &str) -> io::Result<&str> {
        let s = s.trim();
        if let Some(s) = s.strip_prefix('"') {
            s.strip_suffix('"')
                .ok_or_else(|| invalid("Unterminated CUE text"))
        } else {
            Ok(s)
        }
    }
    fn time(s: &str) -> io::Result<Duration> {
        let parts = s
            .split(':')
            .map(str::parse::<u64>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| invalid("Invalid CUE timestamp"))?;
        if parts.len() != 3 || parts[0] > 9999 || parts[1] >= 60 || parts[2] >= 75 {
            return Err(invalid("Invalid CUE timestamp"));
        }
        Ok(Duration::from_secs(parts[0] * 60 + parts[1])
            + Duration::from_nanos(parts[2] * 1_000_000_000 / 75))
    }
    fn parse(text: &str) -> io::Result<(Tags, Vec<Entry>)> {
        let mut album = Tags::default();
        let mut file = None;
        let mut entries: Vec<Entry> = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.len() > 16384 {
                return Err(invalid("CUE line exceeds 16 KiB"));
            }
            let (command, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            match command.to_ascii_uppercase().as_str() {
                "FILE" => {
                    let (name, kind) = if let Some(quoted) = rest.trim().strip_prefix('"') {
                        let end = quoted
                            .find('"')
                            .ok_or_else(|| invalid("Unterminated CUE filename"))?;
                        (&quoted[..end], quoted[end + 1..].trim())
                    } else {
                        rest.trim()
                            .rsplit_once(char::is_whitespace)
                            .ok_or_else(|| invalid("Missing CUE file type"))?
                    };
                    if !["WAVE", "MP3", "AIFF"]
                        .iter()
                        .any(|s| kind.eq_ignore_ascii_case(s))
                    {
                        return Err(invalid(
                            "Unsupported CUE file type; use MP3, FLAC, WAV or Ogg audio",
                        ));
                    }
                    // Windows separators occur in portable CUE sheets too. Reject
                    // absolute/device/URL paths rather than interpreting them differently by OS.
                    let name = name.replace('\\', "/");
                    if name.is_empty()
                        || name.starts_with('/')
                        || name.contains(':')
                        || name.chars().any(char::is_control)
                    {
                        return Err(invalid("CUE audio paths must be relative local filenames"));
                    }
                    let path = PathBuf::from(name);
                    if super::super::formats::Format::from_path(&path).is_none() {
                        return Err(invalid("Unsupported CUE audio format"));
                    }
                    file = Some(path);
                }
                "TRACK" => {
                    let mut words = rest.split_whitespace();
                    let number = words.next().and_then(|n| n.parse::<u32>().ok());
                    if number.is_none_or(|n| n == 0)
                        || words.next() != Some("AUDIO")
                        || words.next().is_some()
                    {
                        return Err(invalid("Only AUDIO tracks are supported in CUE sheets"));
                    }
                    if entries.len() >= 256 {
                        return Err(invalid("CUE sheet exceeds 256 tracks"));
                    }
                    entries.push(Entry {
                        file: file
                            .clone()
                            .ok_or_else(|| invalid("CUE TRACK has no FILE"))?,
                        ..Default::default()
                    });
                }
                "TITLE" | "PERFORMER" => {
                    let text = value(rest)?
                        .chars()
                        .map(|c| if c.is_control() { ' ' } else { c })
                        .take(512)
                        .collect();
                    if let Some(entry) = entries.last_mut() {
                        if command.eq_ignore_ascii_case("TITLE") {
                            entry.title = text;
                        } else {
                            entry.artist = text;
                        }
                    } else if command.eq_ignore_ascii_case("TITLE") {
                        album.album = text;
                    } else {
                        album.artist = text;
                    }
                }
                "INDEX" => {
                    let mut words = rest.split_whitespace();
                    let index = words.next().ok_or_else(|| invalid("Missing CUE index"))?;
                    let timestamp = time(
                        words
                            .next()
                            .ok_or_else(|| invalid("Missing CUE timestamp"))?,
                    )?;
                    if words.next().is_some() {
                        return Err(invalid("Malformed CUE index"));
                    }
                    if index == "01" {
                        let entry = entries
                            .last_mut()
                            .ok_or_else(|| invalid("CUE INDEX has no TRACK"))?;
                        if entry.start.replace(timestamp).is_some() {
                            return Err(invalid("Duplicate CUE INDEX 01"));
                        }
                    }
                }
                _ => {} // REM, catalog and gap directives do not synthesize audio.
            }
        }
        if entries.is_empty() || entries.iter().any(|e| e.start.is_none()) {
            return Err(invalid("CUE tracks require INDEX 01"));
        }
        for pair in entries.windows(2) {
            if pair[0].file == pair[1].file && pair[0].start >= pair[1].start {
                return Err(invalid(
                    "CUE track positions must increase within each file",
                ));
            }
        }
        Ok((album, entries))
    }
    pub(in crate::plugins::mp3_player) fn load(
        path: &Path,
        cancel: &crate::task::Cancellation,
    ) -> io::Result<Vec<ImportedTrack>> {
        cancel.check()?;
        let file = crate::filesystem::open_regular(path)?;
        let before = file.metadata()?;
        if before.len() > MAX_BYTES {
            return Err(invalid("CUE sheet exceeds 1 MiB"));
        }
        let mut bytes = Vec::new();
        file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(invalid("CUE sheet exceeds 1 MiB"));
        }
        let after = std::fs::symlink_metadata(path)?;
        if !crate::platform_fs::same_identity(&before, &after)
            || before.len() != after.len()
            || before.modified()? != after.modified()?
        {
            return Err(invalid("CUE sheet changed while importing"));
        }
        let format = if bytes.starts_with(b"\xff\xfe") {
            crate::text_encoding::TextEncoding::Utf16Le.default_format()
        } else if bytes.starts_with(b"\xfe\xff") {
            crate::text_encoding::TextEncoding::Utf16Be.default_format()
        } else {
            crate::text_encoding::TextFormat::from(bytes.starts_with(b"\xef\xbb\xbf"))
        };
        let text = format
            .decode(&bytes, false)
            .map_err(|_| invalid("CUE sheet must be UTF-8 or BOM-marked UTF-16"))?;
        let (album, entries) = parse(&text)?;
        let mut metadata = HashMap::new();
        let mut tracks = Vec::new();
        for (i, entry) in entries.iter().enumerate() {
            cancel.check()?;
            let audio = path.parent().unwrap_or(Path::new(".")).join(&entry.file);
            if !metadata.contains_key(&audio) {
                let mut file = crate::filesystem::open_regular(&audio)?;
                let before = file.metadata()?;
                let info = super::super::metadata::read(&mut file, cancel)?;
                let after = file.metadata()?;
                if !crate::platform_fs::owns(&audio, &after)
                    || before.len() != after.len()
                    || before.modified()? != after.modified()?
                {
                    return Err(invalid("CUE audio changed while importing"));
                }
                metadata.insert(audio.clone(), info.duration);
            }
            let start = entry.start.unwrap();
            let end = entries
                .get(i + 1)
                .filter(|next| next.file == entry.file)
                .and_then(|next| next.start)
                .or(metadata[&audio]);
            if end.is_some_and(|end| start >= end)
                || metadata[&audio].is_some_and(|length| end.is_some_and(|end| end > length))
            {
                return Err(invalid("CUE track lies beyond the audio duration"));
            }
            tracks.push((
                audio,
                Tags {
                    title: if entry.title.is_empty() {
                        format!("Track {:02}", i + 1)
                    } else {
                        entry.title.clone()
                    },
                    artist: if entry.artist.is_empty() {
                        album.artist.clone()
                    } else {
                        entry.artist.clone()
                    },
                    album: album.album.clone(),
                },
                end.map(|end| end - start),
                Some(Segment {
                    sheet: path.into(),
                    start,
                    end,
                }),
            ));
        }
        cancel.check()?;
        Ok(tracks)
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn boundaries_metadata_and_multiple_files() {
            let (tags, entries) = parse("PERFORMER \"Ёлка\"\nTITLE \"Album\"\nFILE \"disc one.flac\" WAVE\nTRACK 01 AUDIO\nTITLE \"Первый\"\nINDEX 01 00:00:00\nTRACK 02 AUDIO\nINDEX 00 00:59:00\nINDEX 01 01:00:37\nFILE two.wav WAVE\nTRACK 03 AUDIO\nINDEX 01 00:00:00").unwrap();
            assert_eq!(tags.artist, "Ёлка");
            assert_eq!(tags.album, "Album");
            assert_eq!(entries[0].title, "Первый");
            assert_eq!(
                entries[1].start,
                Some(Duration::from_secs(60) + Duration::from_nanos(37 * 1_000_000_000 / 75))
            );
            assert_eq!(entries[2].start, Some(Duration::ZERO));
        }
        #[test]
        fn windows_relative_separators_crlf_and_unsafe_roots_are_portable() {
            let (_, entries) =
                parse("FILE \"music\\Ёлка.wav\" WAVE\r\nTRACK 01 AUDIO\r\nINDEX 01 00:00:00\r\n")
                    .unwrap();
            assert_eq!(entries[0].file, PathBuf::from("music").join("Ёлка.wav"));
            for name in [
                r"C:\album.wav",
                r"C:album.wav",
                r"\\server\share\album.wav",
                r"\\?\C:\album.wav",
                "/album.wav",
                "https://host/album.wav",
                "album.wav:stream",
                "bad\0.wav",
            ] {
                assert!(
                    parse(&format!(
                        "FILE \"{name}\" WAVE\nTRACK 01 AUDIO\nINDEX 01 00:00:00"
                    ))
                    .is_err(),
                    "{name:?}"
                );
            }
            let mut text = String::from("FILE album.wav WAVE\n");
            for i in 0..257 {
                text.push_str(&format!(
                    "TRACK {} AUDIO\nINDEX 01 00:{:02}:{:02}\n",
                    i + 1,
                    i / 75,
                    i % 75
                ));
            }
            assert!(parse(&text).is_err());
            assert!(parse(&"x".repeat(16385)).is_err());
        }
        #[test]
        fn malformed_unsupported_and_unbounded_sheets_are_rejected() {
            for text in ["", "FILE x.wav WAVE\nTRACK 01 AUDIO", "FILE /tmp/x.wav WAVE", "FILE C:\\x.wav WAVE", "FILE x.bin BINARY", "FILE x.wav WAVE\nTRACK 01 MODE1/2352", "FILE x.wav WAVE\nTRACK 01 AUDIO\nINDEX 01 00:00:75", "FILE x.wav WAVE\nTRACK 01 AUDIO\nINDEX 01 00:60:00", "FILE x.wav WAVE\nTRACK 01 AUDIO\nINDEX 01 00:01:00\nTRACK 02 AUDIO\nINDEX 01 00:00:00"] { assert!(parse(text).is_err(), "{text}"); }
        }
    }
}
#[cfg(all(
    feature = "audio",
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
pub(super) use reader::load;
