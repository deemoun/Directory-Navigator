# Directory Navigator

## Current status — published stable 1.1.21

Directory Navigator **1.1.21 is published** on
[crates.io](https://crates.io/crates/directory-navigator/1.1.21). The release uses
[source commit `49b8edf`](https://github.com/deemoun/Directory-Navigator/commit/49b8edf14157d5c9061b2ca444e7954538bc9df3)
plus the reviewed manifest/lockfile version bump to 1.1.21. Locked publication
used Rust 1.100 (`cargo +1.100.0 publish --locked --allow-dirty`); the only pending
checkout changes at publication were those two version edits. Cargo confirmed
registry availability, and an independent public crates.io API lookup confirmed
1.1.21 is not yanked and matches the local package SHA-256:
`7892c28010b4a0ddaa9484ea47d726f00832e7305e723a4d483643a48433fc72`.

See the [English README](README.md), [Russian README](README.ru.md) and
[user guide](docs/USER_GUIDE.md) for supported workflows and platform setup.
Version 1.1.9 was the first stable release. Configuration format and dependencies
are unchanged in this release. Acoustic transfers and Note Trainer remain
optional-build experiments, disabled by default; normal builds include music audio.

### Included in 1.1.21

- Video Merge offers **Compress MP4 — software H.264** (default CRF 23) and
  **Compress MP4 — software H.265** (default CRF 28), for one clip or a merge list.
  Both explicitly re-encode, preserving source resolution and exact FPS unless
  customized. Advanced settings can override quality. H.265 requires libx265 and
  HEVC playback support and is slower in software; H.264 requires libx264.
  CRF values are codec-specific, encoding is lossy, and already compressed media
  is not guaranteed to shrink. Automatic processing and existing HDR conversion,
  source checks, cancellation, staging and replacement safeguards remain intact.
- Permanent-deletion errors show recorded completed removals and offer **Open
  containing folder** and **Copy details**, using typed native paths and the
  OS/internal clipboard bridge. Neither action repeats deletion; the opposite
  pane stays unchanged. Modal identities reject stale actions.
- Settings-save errors offer **Retry saving**, with Close still the default.
  Explicit retries preserve locking and external-change guards, replace a failed
  owned dialog rather than stacking it, and never resume a cancelled quit.
- Transfer cancellation is checked immediately before publication, including
  compatibility fallback commit. Post-publication directory-sync failures record
  a published destination, unconfirmed durability and retained Move source.
  Earlier completed items remain; no restart/resume behavior is introduced.
- Turbo Vision remains pinned to **4.2.0**. Earlier deletion, icon/packaging,
  diagnostics and review improvements remain included.

### Verified 1.1.21 release CI

[Unified release run 66](https://github.com/deemoun/Directory-Navigator/actions/runs/47599954235)
completed successfully for 1.1.21 on the source commit above, applying the release
version before building. All five platform jobs passed: macOS ARM64/Intel,
Linux ARM64/x86-64 and Windows x86-64, along with validation and release-asset jobs.
Windows, Linux and macOS ARM64 use the configured core tests, strict all-target
Clippy, no-audio checks, release build and package gate. Intel macOS retains its
lighter build/CLI smoke/package gate; skipped full tests and Clippy are not full
suite coverage. This was an inspected existing run; publication and this status
update did not trigger CI. CI does not establish physical-drive or exhaustive
interactive runtime coverage.

### Local validation and publication evidence

- Recovery implementation validation passed **1,547 native tests, 15 existing
  ignores** before the final compatibility-fallback cancellation regression.
  Its subsequent affected operations suite passed **39 tests, 1 existing ignore**,
  plus the stale-message-action regression. These are implementation-stage counts,
  not a new full-suite run against the final published package.
- Compression validation passed **15 Video Merge library tests, 5 existing
  opt-in/process-fixture ignores**, the draft/capability regression, **8 plugin UI
  tests** and **7 localization tests**. Separately invoked real FFmpeg fixtures
  produced H.264/H.265 outputs of 33,603/25,771 bytes from a 227,118-byte lossless
  source, preserving 320×180, 30000/1001 FPS and source content; HEVC used `hvc1`.
  These measurements do not predict savings for user media.
- The rebuilt-release Video Merge terminal suite passed **12 tests, 1 existing
  fixture ignore**, covering both selections and terminal restoration. Private
  deletion-action and EN/RU settings-retry terminal scenarios also passed during
  implementation. Strict native/Intel macOS all-target Clippy and
  no-default-features checks passed during this work. The final locked release
  executable reports **Directory Navigator 1.1.21**.
- Publication preparation passed **57 Python helper tests**, **16 standalone
  workflow-policy tests**, formatting, inventory/version and diff checks. The
  **539-file** crate (14.3 MiB uncompressed, about 6.5 MiB compressed) passed
  `cargo +1.100.0 publish --dry-run --locked --allow-dirty` and packaged-source
  verification. Cargo warned about the already-locked, yanked transitive
  `pin-project-lite 0.2.17`; verification succeeded without changing the lockfile.
  Locked publication and independent registry checksum verification then passed.
- Local runtime coverage is macOS ARM64. Full local Linux/Windows cross-checks
  remained blocked by missing `x86_64-linux-gnu-gcc` and `ml64.exe`; successful
  release CI is separate evidence. Physical disconnection/power-loss, Windows
  desktop interaction and current-change Linux interactive runtime checks were
  not performed locally.

The following older publication and implementation records preserve results as
recorded at their respective stages. Statements about source-only work, older
executable versions or no publication apply to those stages, not current status.

## Source follow-up — compact Music Player and CUE playlists

The working tree keeps the player compact when opening music and adds bounded
CUE import for supported local audio files, including named tracks and INDEX 01
playback/seek boundaries. UTF-8 and BOM-marked UTF-16 sheets are supported; no
legacy encoding is guessed. Existing plugin enablement and no-audio behavior
remain; CUE Enter opening works without enabling automatic ordinary-audio opening.
These changes are not in published 1.1.21. No dependencies, configuration-format
changes or version bump were introduced.

Local macOS ARM64 validation passed **1,558 native tests, 16 existing ignores**,
plus the final **49 focused player tests**, **17 player UI tests**, **7 localization
tests**, **17 no-audio tests** and **57 Python helper tests**. Strict native
all-target Clippy, no-default-features, formatting, local documentation links and
diff checks passed. The locked release was rebuilt and reports **1.1.21**; its
Unicode/CUE and music terminal harnesses passed **16 tests, 1 existing audible
fixture ignore**, including compact/expanded views, queue titles/durations,
resizing and terminal restoration. Decoder/seek tests cover all four supported
audio formats without an output device; audible CUE playback was not assessed.

Linux and Windows cross-Clippy attempts stopped in dependencies before reaching
DN: the GNU cross-compiler was missing and Windows C headers (`assert.h`) were
unavailable. These are blocked checks, not passing platform validation. No Linux
or Windows runtime or current-change CI result is claimed. No workflow,
publication, commit or push was performed for this follow-up.

A subsequent CI-compatibility review added portable CRLF/Windows-separator,
UTF-8 BOM/UTF-16 BE, unsafe-path/record-limit and no-audio CUE association
regressions. Unified release now includes the audio-enabled `mp3_player`
integration suite in its existing core gate, guarded by workflow-policy mutations
under LF/CRLF/mixed endings; the lighter Intel macOS gate remains unchanged.
This pass passed **51 player unit tests, 17 player UI tests, 18 no-audio tests,
7 localization tests, 16 workflow-policy tests and 57 helper tests**. Native strict
Clippy passed for default and all features; no-default-features and the optional
acoustic/Note Trainer combination without music audio also checked successfully.
The locked default-feature release was rebuilt, still **1.1.21**. Linux/Windows
cross-Clippy remained blocked by the missing GNU compiler/Windows C headers above;
no current-change CI or Linux/Windows runtime success is inferred from local
checks. The earlier full-native count above was not rerun for this test/CI-only
addition. No dependency, version or configuration change was made.

## Historical publication and validation — stable 1.1.20

Directory Navigator **1.1.20 is published** on
[crates.io](https://crates.io/crates/directory-navigator/1.1.20), from source commit
[`a1b7b5e`](https://github.com/deemoun/Directory-Navigator/commit/a1b7b5e4020860de7264421d7ad59d4640c4e1fd).
Locked publication used Rust 1.100 (`cargo +1.100.0 publish --locked`). Cargo
confirmed registry availability; an independent public crates.io API lookup
confirmed 1.1.20 is available and not yanked, with the same SHA-256 as the local
crate archive:
`f758bc11bb3012ed7757fa229879c2c5cef0f1ebadf5f3657b28fbdf8abe85d4`.

See the [English README](README.md), [Russian README](README.ru.md) and
[user guide](docs/USER_GUIDE.md) for supported workflows and platform setup.
Version 1.1.9 was the first stable release. This release changes no configuration
version. Acoustic transfers and Note Trainer remain optional-build experiments,
disabled by default; normal builds include music audio support.

### Included in 1.1.20

- Permanent-deletion failures identify the affected item and removal/check step.
  Ordinary Delete dialogs and Transfer Center share EN/RU explanations for access
  restrictions, read-only filesystems and directories that acquire new children.
  Progress records completed removals promptly; messages distinguish remaining
  work from items already permanently deleted. DN does not change permissions or
  elevate access automatically. A post-deletion parent-sync failure explicitly
  says the deletion completed rather than claiming the source was retained.
- Windows directory reparse points remain traversal leaves and are removed as
  entries. Read-only attributes are not assumed to deny deletion: modern Rust's
  Windows removal supports read-only files. The regression compares DN with
  native removal on the same filesystem, and a separate held-handle test verifies
  genuine delete-sharing refusal, retained contents/attributes and success after
  the handle closes. The specific cause of the originally reported Linux denial
  was not established without its original error.
- Turbo Vision is pinned to **4.2.0**, with framework default features disabled.
  DN retains its EN/RU catalogs, cell/grapheme transport and terminal ownership;
  no Fluent migration or registry-source patch is applied. An audited 4.1.0/4.2.0
  comparison found a previously blank Russian editor encoding caption now visible
  at 80 columns. Only 12 affected hashes out of 320 shared frames were updated,
  with explicit caption regression coverage.
- Settings-save errors provide cause-specific recovery steps for external changes,
  locks, permissions, read-only storage and insufficient space. Current preferences
  remain in memory, and Close/Esc returns control. Reloading settings is not
  suggested as a repair for write permissions or storage errors.
- The retro icon, macOS `DN.app` Dock launcher, Linux desktop/package assets,
  Windows icon resources, About update notice and everyday diagnostics/review
  polish described below are included by 1.1.20; their implementation-stage notes
  are historical, not outstanding source-only work.

### Verified release CI, separately from local checks

[Unified release run 65](https://github.com/deemoun/Directory-Navigator/actions/runs/47496931394)
completed successfully on the exact published commit. All five platform build
jobs passed: macOS ARM64/Intel, Linux ARM64/x86-64 and Windows x86-64. Windows,
Linux and macOS ARM64 passed the configured core tests, strict all-target Clippy,
no-audio tests, release build and package verification. Intel macOS deliberately
uses the lighter build/CLI smoke/package gate; its skipped full tests and Clippy
must not be described as passing a full suite. The release asset job also passed.
This was an inspected existing run; no workflow was triggered during publication
or this documentation refresh. CI is not evidence of physical-device, desktop
launcher or exhaustive interactive runtime testing.

### Local validation and publication evidence

- The deletion implementation's full native macOS ARM64 run passed **1,539 tests,
  15 existing ignores**, before the version bump and final Windows-only test
  correction. This is implementation-stage evidence, not a fresh full-suite run
  against the final published source. The corrected operations suite passed
  **21 native tests**; its Windows-only cases subsequently passed the release CI
  test step. Version/About/update-check and workflow-policy checks also passed.
- Strict native and Intel macOS all-target Clippy, no-default-features, formatting
  and diff checks passed during this work. The rebuilt 1.1.20 executable reported
  `Directory Navigator 1.1.20`; its private permanent-deletion permission-error
  terminal scenario passed, retaining blocked files and restoring the terminal.
  Local full Linux/Windows cross-checks were blocked by missing GNU cross-compiler
  and Windows assembler/SDK tools. The successful CI results above are separate
  evidence, not a reinterpretation of those blocked local checks. Manual Linux deletion
  checks on user systems, Windows desktop interaction and physical external-drive
  runtime checks remain unavailable locally.
- Publication preparation passed **57 Python helper tests** and verified the clean
  manifest/lockfile version, package inventory and required sources/docs/notices.
  The **538-file** crate (14.2 MiB uncompressed, about 6.5 MiB compressed) passed
  `cargo +1.100.0 publish --dry-run --locked` and packaged-source verification.
  Cargo reported a non-blocking warning about the already-locked, yanked transitive
  `pin-project-lite 0.2.17`; the lockfile was preserved and verification succeeded.
  Publication was then verified independently through the public registry API.

## Historical implementation validation — recovery included in 1.1.21

The following implementation-stage notes predate the 1.1.21 version bump and
publication. These recovery additions are now included in published 1.1.21;
configuration format and dependencies were unchanged:

- Permanent-deletion errors show the recorded deleted-item count and offer
  **Open containing folder** and **Copy details**. Native parent paths come from
  typed operation context, never displayed strings. Opening uses normal panel
  navigation and leaves the opposite pane unchanged; copying uses the OS/internal
  clipboard bridge and keeps the message open. Neither action repeats deletion.
- Settings-save errors offer **Retry saving**, with Close still the default.
  Explicit retries retain preferences and reuse normal locking/external-change
  checks. Repeated failures replace the owned error rather than stacking it;
  successful retries do not resume a previously cancelled quit.
- Transfer regressions cover injected source disconnects, disk/write failures,
  staged/direct cleanup, verification cancellation and cancellation immediately
  before publication, including the compatibility fallback's final commit.
  Post-publication directory-sync failures record the published destination,
  unconfirmed durability and retained source, without pretending nothing arrived
  or allowing Move source cleanup. Completed earlier items remain; no replay or
  restart/resume feature is introduced.

Controls use shared bounds, palettes and keyboard/mouse dispatch at 80×25 in
EN/RU. Actions are tied to their live modal IDs; stale actions cannot save, copy
or navigate a replacement dialog. Layout/painting performs no filesystem work.
Physical disconnect/power-loss tests and current-change Linux/Windows runtime
coverage remain separate from injected failures and earlier release CI.

Local validation: the full native run passed **1,547 tests, 15 existing
ignores**. The final compatibility-fallback cancellation regression was added
and fixed afterward; the affected operations suite then passed **39 tests
(1 existing ignore)**, plus the stale-message-action regression. Final focused
error/operation/transfer suites, strict native all-target Clippy and
no-default-features checks passed. Intel macOS all-target Clippy passed during
this work. The unchanged-version release was rebuilt with `--locked` and reported
1.1.20; its deletion-action and EN/RU settings-retry terminal scenarios passed
with restoration after exit. Helper/policy checks passed **57 Python tests and
16 standalone workflow-policy tests**. Formatting, local links and diff checks
passed. Local Linux x86-64 and Windows all-target Clippy attempts stopped before
DN at missing `x86_64-linux-gnu-gcc` and `ml64.exe`; these are blocked checks, not
successful current-change platform CI. No workflow or publication was performed.

### Historical implementation validation — MP4 compression included in 1.1.21

A follow-up adds **Compress MP4 — software H.265**, with CRF 28 by default and
Advanced quality overrides. H.264 stays the compatibility choice at CRF 23.
Both explicitly re-encode while keeping requested source size/FPS; H.265 requires
libx265 and HEVC playback support, is slower in software, and never silently falls
back to another encoder. CRF values are codec-specific. No configuration fields,
dependencies or versions change.

H.265 follow-up validation passed the focused library, draft/capability, EN/RU UI
and localization suites, native/Intel strict Clippy and no-default-features.
The private real-FFmpeg fixture produced 33,603 bytes with H.264 and 25,771 with
H.265 from the same 227,118-byte source, preserving 320×180, 30000/1001 FPS and
source content; HEVC output used `hvc1`. These are fixture-specific measurements.
The rebuilt-release terminal suite passed 12 tests (1 existing fixture ignore),
exercising both compression selections and terminal restoration. The 57 helper
and 16 workflow-policy tests passed. Linux/Windows full cross-checks remained
blocked by missing GNU compiler/Windows assembler tools; no current-change CI or
non-Mac runtime is claimed. Release remains 1.1.20, with no publication.

The Processing selector adds **Compress MP4 — software H.264** for one clip or a
merge list. The explicit preset forces libx264 re-encoding at CRF 23 by default;
source size and exact FPS remain unchanged unless edited, and Advanced can override
quality. Ordinary Automatic stream-copy/hardware behavior stays unchanged.
Selection survives asynchronous capability refresh; unavailable libx264 is reported.
This is lossy encoding, with no guarantee of a smaller file for already compressed
sources. Existing source identity, cancellation, HDR conversion, staging and
replacement safeguards remain. No dependency, configuration or version change is
introduced, and this follow-up is not in the published 1.1.20 crate.

Focused validation passed 15 Video Merge library tests (5 opt-in/process-fixture
ignores), the compression draft/capability regression, 8 plugin UI tests and 7
localization tests. A separately invoked real FFmpeg/libx264 test compressed a
private lossless fixture from 227,118 to 33,603 bytes, retained 320×180 and
30000/1001 FPS, and verified unchanged source content. This is fixture-specific
size evidence, not a guarantee for user media. The rebuilt-release terminal suite
passed 12 tests (1 existing fixture ignore), including compression selection and
terminal restoration. Native/Intel strict all-target Clippy, no-default-features,
57 helper tests, 16 workflow-policy tests, formatting and diff checks passed.
Full Linux/Windows cross-Clippy attempts remain blocked by missing GNU compiler
and Windows assembler tools; no current-change CI or non-Mac runtime is claimed.
The normal locked release still reports 1.1.20; prior uncommitted recovery work is
preserved. No publication, version bump or dependency change was made.

## Historical implementation and release evidence

The sections below preserve earlier versions, test counts, blocked local checks
and statements that no publication/CI had occurred **at that stage**. They do not
supersede the published 1.1.21 status or the release CI evidence above.

### Historical publication — stable 1.1.18

Directory Navigator **1.1.18 is published** on
[crates.io](https://crates.io/crates/directory-navigator/1.1.18). Locked publication
used Rust 1.100 (`cargo +1.100.0 publish --locked`, with incremental compilation
disabled). Cargo confirmed registry availability; an independent public crates.io
API lookup confirmed version 1.1.18 is available and not yanked.

This release includes cache-location inspection on macOS, Linux and Windows,
reviewed Linux user-cache cleanup, the extension filter picker and optional Note
Trainer. Acoustic and Note Trainer remain outside default builds; both plugins
are experimental and disabled by default. No configuration-version change was
introduced. Normal builds include music audio support. DOS launcher and Video
Merge remain opt-in; Video Merge has no Experimental label. Bluetooth transfers
is enabled by default while preserving explicit disabled choices. Enabling
plugins does not start receivers, open audio/Bluetooth devices or launch games
automatically.

See the [English README](README.md), [Russian README](README.ru.md) and
[user guide](docs/USER_GUIDE.md) for supported workflows, installation, controls,
safeguards and limits.

### Historical desktop packaging implementation — included by 1.1.20

The working tree adds the approved retro DN icon to Windows MSVC executables,
Windows ZIPs, Linux desktop entries/theme icons and Debian/PPA packages. macOS
archives add a self-contained `DN.app` Dock launcher that opens a fresh Terminal
window; regular terminal launches remain available. These are post-publication
packaging changes, not contents of the published 1.1.18 crate. Version and
configuration format are unchanged. See [desktop packaging](docs/DESKTOP_PACKAGING.md).

Initial icon implementation validation: the full native suite passed 1,526 tests
with 15 existing ignores; 52 Python helper tests and 15 standalone workflow-policy
tests also passed. macOS ARM64 produced an ad-hoc signed bundle and an extracted release
archive with successful signature/version checks; native launcher/path-quoting
fixtures passed. Strict native and Intel macOS all-target Clippy,
no-default-features and 11 rebuilt-release PTY tests passed. A standalone Windows
MSVC PE fixture linked the icon resources successfully. Complete Linux/Windows
cross-checks remain blocked by the missing GNU cross-compiler/Windows SDK;
no Linux/Windows desktop installation, Dock-click or taskbar runtime check is
claimed. No workflow was run.

Follow-up local CI-compatibility review passed 57 helper tests and 16 workflow-policy
tests, including LF/CRLF/mixed-line-ending mutations, complete mocked ARM64/Intel
Mac app archives and explicit isolation from Mac tools on Linux/Windows. Archive
ordering now uses portable member names and executable/document permissions are
explicit, with regressions simulating Windows host behavior. Lightweight helper
tests run on all unified-release build runners and in the separate Windows build.
Native/Intel strict Clippy and no-default-features checks passed; a freshly
extracted ARM64 Mac archive passed signature/version checks. All six icon images
were verified in a real Windows MSVC PE link fixture; the build-script link flags
were checked for all five release targets. This is local evidence; full Linux and
Windows compilation/runtime coverage and actual GitHub matrix results remain
unavailable. The full native suite above was not rerun for this test-focused review.


### Historical 1.1.19 preparation — About update notice

The working tree adds a session-cached, five-second background check of the
latest published stable GitHub release when About opens. A newer version adds
a red EN/RU notice, clickable or reachable with U, linking to the fixed latest
release page. Current/offline/invalid/draft/prerelease responses remain silent;
there is no startup check or automatic installation. The bounded response contains
no user paths or credentials. HTTPS uses ureq with Rustls/Ring. Version remains
1.1.19; this preparation is not publication.

Local validation: 1,530 native tests passed with 15 existing ignores in an
isolated run; 57 helper tests, native/Intel strict Clippy, no-default-features,
formatting and diff checks passed. The rebuilt release reported 1.1.19 and its
EN/RU About resize/terminal-restoration scenario passed. Overlapping full test
runs exposed the existing Quick directories double-click test's 400 ms timing
sensitivity; the unchanged scenario passed in the isolated full run. Linux and
Windows cross-checks remain blocked by the missing GNU cross-compiler/Windows
SDK. No platform CI or publication was performed.

### Historical upgrade validation — Turbo Vision 4.2.0 (included in 1.1.20)

The framework is pinned to 4.2.0, retaining disabled default features and DN's
own EN/RU catalogs, cell/grapheme adapters and terminal ownership. DN remains
1.1.19. No registry source patch or Fluent migration is applied.

A direct 4.1.0/4.2.0 cell comparison identified the only shared-frame changes:
the previously blank Russian editor encoding caption is visible at 80 columns.
Only the 12 affected hashes out of 320 were updated; explicit clipped-caption
and frame assertions cover the fix. Historical 4.1.0 migration evidence below
remains historical. Runtime/platform evidence for this update is separate from
older release results.

Upgrade validation on macOS ARM64 passed 1,533 native tests with 15 existing
ignores, 57 helper tests and 16 workflow-policy tests. Native/Intel strict
all-target Clippy and no-default-features checks passed. Four rebuilt-release
terminal scenarios covered encoding, About, settings errors and custom colors,
with terminal restoration. The release executable still reports 1.1.19.

The published 4.2.0 core library, using the dependency graph's disabled default
features, passed direct locked checks for Windows MSVC and Linux x86-64/ARM64.
These are library checks, not full DN builds or runtime evidence. Full DN
cross-checks still stop in Ring at missing Windows SDK headers/GNU cross-compilers.
Actual Linux/Windows runtime checks and platform CI were unavailable; no workflow
was triggered. The crate prepared at that stage did not include this upgrade; published 1.1.20 does.

### 1.1.18 local release validation and coverage

Release-candidate validation on macOS ARM64 passed **746 core release-gate tests**
(7 existing ignores), **17 no-audio player/settings tests**, **10 cache terminal
tests against the rebuilt release**, and **44 Python helper tests**. Strict Rust
1.100 all-target Clippy, no-default-features, formatting and diff checks passed.
The locked normal release executable reported `Directory Navigator 1.1.18`;
terminal checks included restoration after exit.

The publish dry run verified the 515-file crate and compiled its packaged sources
using Rust 1.100. All 513 non-generated archive inputs matched the checkout;
sources, locales, documentation and dependency notices were included. Initial
verification attempts with the default compiler stalled without diagnostics;
disabling incremental caching alone did not resolve the stall. Verification and
publication succeeded with Rust 1.100. The cause of the earlier stall was not
established.

Actual Linux cleanup and Windows runtime checks were unavailable. Full Linux
x86_64/ARM64 cross-checks were blocked by missing cross-compilers; Windows checks
were blocked by missing SDK headers in Ring. Isolated Linux mount-query checks
and Windows test-helper compiler checks are limited evidence, not full DN builds,
runtime validation or platform CI results. No CI workflow was started for these
local checks or publication. Earlier implementation-stage full-suite counts below
are historical; they are not fresh 1.1.18 release runs.

### Historical publication — stable 1.1.17

Directory Navigator **1.1.17 is published** on
[crates.io](https://crates.io/crates/directory-navigator/1.1.17). Publication used
`cargo publish --locked` from clean source commit `dff31b2`; Cargo confirmed
registry availability, and a separate public registry lookup confirmed version
1.1.17 is available and not yanked. The crate is `directory-navigator`; the
installed command remains `dn`. macOS, Linux and Windows remain supported.
Version 1.1.9 was the first stable release.

Version 1.1.17 is a DOSBox-X detection patch on top of 1.1.16. The latter includes
the portable PNG/JPEG/WebP viewer, shared DOS settings and saved Windows 9x image
profiles, optional extra DOS drives and window-resolution controls, persistent
command history, comparison filters/refresh, Transfer Center actions and visual
polish. Implementation-stage records below retain their original validation
versions and results; they are not claims of fresh 1.1.18 platform coverage.

## Everyday diagnostics and review polish — included by 1.1.20

This section records implementation-stage validation; the functionality is now shipped.
System Information adds a snapshot report preview and explicit clipboard copy.
Paths are hidden by default; raw causes, credentials, connection details and
command history are excluded. Enabled/compiled plugin states are included;
external tools and devices are not probed. The existing OS/internal clipboard,
ownership and focus paths are reused. Cleanup review adds case-insensitive
relative-path search and Name/Size/Age ordering over captured metadata, preserving
native checkbox identities and displaying selected bytes even for hidden matches.
Free-space failures now retain StorageFull, and transfer advice uses typed
read-only, file-too-large and connection errors. Details preserve original causes
and progress, distinguish publication from Move source removal, and introduce no
retry. No dependency, configuration or DN version change is made.

Validation on macOS ARM64: the full native suite passed 1,526 tests (15 existing
ignores), including 38 cache/cleanup tests, 22 utility tests and the 11-test
cache/report terminal suite. The terminal suite also passed twice in focused
runs. A real report End-navigation regression was corrected by sharing the
prepared viewport between rendering and scrolling; search/sort Enter handling
has regression coverage against accidental cleanup. Typed drive failures are
injected in private fixtures, retaining original errors, progress and sources.

Rust 1.100 strict all-target Clippy passed for default and combined acoustic/
note-trainer features. No-default-features, 17 no-audio tests, 44 Python helpers,
workflow-policy checks, local documentation links, formatting and diff checks
passed. The normal locked release was rebuilt and reports 1.1.18; all 11 cache/
report terminal tests passed against that exact binary with terminal restoration.
No dependency, configuration or version bump, publication or CI run occurred.

Linux x86_64/ARM64 and Windows cross-Clippy attempts stopped before DN in Ring:
Linux cross-compilers and Windows SDK headers are missing on this host. Those
checks are not passing platform CI evidence. Actual Linux cleanup, physical
external-drive/disconnect tests and Windows runtime remain unavailable; native
coverage uses private macOS PTYs and injected filesystem failures.

## Changes released in 1.1.18 — cache and temporary directories

The default-enabled plugin offers inspection on macOS, Linux and Windows.
Recursive analysis starts only through Analyze/Analyze all, runs in the
background, and labels partial or stale apparent-size measurements explicitly.
Locations can overlap, so there is no grand total or claim of reclaimable space.

Linux Clean… reviews privately controlled regular user-cache files unchanged for
at least seven days. Per-file selections and Select all/none determine which
files are moved to Trash; confirmation defaults to Cancel. Captured identities
are checked again. There is no permanent-delete fallback or arbitrary-folder
cleanup. Stopping keeps confirmed Trash moves and cancels remaining work;
directories, links, mounts, recent files and protected locations are excluded.

Cleanup polish adds host-owned per-file selections, Select all/none, checked-only
execution against captured identities, throttled preparation counters, and
distinct empty/partial/failed inspection messages. Unreadable entries retain their
first original cause separately from recent files and policy exclusions. Typed
last-cleanup reports retain selected/confirmed/unselected counts and errors
through Analyze/Refresh; unconfirmed work is not described as retained sources.

### Historical cleanup polish and compatibility validation

Validation on macOS ARM64: all 37 focused cache/cleanup tests and the full native
run passed (1,521 passed, 15 existing ignores). Rust 1.100 strict all-target Clippy
passed for default and combined acoustic/note-trainer features. No-default-features,
no-audio player/settings tests, localization, workflow policy, all 44 Python
helpers, formatting and diff checks passed. An unrelated DOSBox mock-readiness
race found by the full run was corrected to await both complete output files;
its new regression was demonstrated failing first, and its 17-test terminal
suite passed twice and within the full run. No timeout or retry workaround was
added.

The locked normal release was rebuilt and reports 1.1.17. Both runs of the
private cache terminal suite passed against that exact binary (10 tests each),
including analysis, help, navigation, resize and terminal restoration. The
Linux-only cleanup terminal scenario was not executed on this Mac.

Linux cleanup runtime remains untested here; private FreeDesktop Trash fixtures
exercise selected-only moves and safety checks without touching user caches.
Full Linux x86_64/ARM64 cross-checks remain blocked by missing cross-compilers,
and Windows by missing SDK headers in Ring. These are unavailable checks, not
passing platform CI evidence. No CI was started.

The follow-up compatibility review found two Unix-only cleanup test helpers
guarded only by `cfg(test)`. Both now use `cfg(all(test, unix))`, matching their
callers and avoiding unused-function failures in Windows test Clippy. An isolated
Windows-compiler check of those exact helper declarations failed before the fix
and passed afterward. The Linux mount-query implementation also passed isolated
x86_64/ARM64 Clippy against the pinned libc; this does not replace full DN builds.
Fresh native Rust 1.100 checks passed all 37 focused tests, strict all-target
Clippy, no-default-features, localization/settings/workflow suites and 44 helper
tests. The locked release was rebuilt again and reports 1.1.17. Full Linux and
Windows checks were attempted again and remain blocked by the compiler/SDK
limitations above; actual Linux cleanup and Windows runtime remain unverified.
The broader native library run passed 512 tests (7 existing ignores), and all
10 cache terminal tests passed against the rebuilt release with restoration.

### Earlier cleanup implementation and validation

Clean… now prepares a bounded review of old, regular, privately controlled user-
cache files beneath the home folder. Confirmation defaults to Cancel and uses
Trash only; no permanent-delete fallback or arbitrary directory selection exists.
Links, hard links, mounted paths, recent files, directories and valuable/system
locations are excluded. Reviewed identities are checked again, cancellation keeps
completed Trash moves, and measurements become stale. No new dependency, setting
or version change was added.

Validation on macOS ARM64: the broad native run passed 1,511 tests (15 existing
ignores); after the final absolute-path guard, all 29 focused cache/cleanup tests
passed. Rust 1.100 strict all-target Clippy passed for default and combined
optional features. No-default-features checks, no-audio player/settings tests,
EN/RU localization, workflow policy, 44 Python helpers, formatting and diff
checks passed. The locked release reports 1.1.17 and passed two private cache
terminal walkthroughs with restoration. Destructive behavior was tested only
against private FreeDesktop Trash fixtures, never personal caches. The target
cleanup terminal scenario is present but could not run locally. The exact native
mount-query function checked/Clippied for GNU x86_64 and ARM64 in an isolated
crate with the real pinned libc dependency; this is not a full DN cross-build or
runtime test. Full GNU cross-checks remain blocked by missing cross-compilers;
Windows remains blocked by missing SDK headers in Ring. Real cleanup runtime,
Windows runtime and Intel Mac runtime were unavailable. No CI was started.

### Earlier inventory-only implementation and validation

The macOS catalog also includes installed Applications folders, shared/user
Application Support, user app/group containers and MobileSync device backups.
These seven entries distinguish installed software and valuable data from caches.
Analysis remains explicit/read-only; overlapping entries have no combined total.
No system applications, uninstalling, configuration or dependency changes were added.
Application-location validation on macOS ARM64: 1,501 native tests passed
(15 existing ignores), including 18 focused cache tests. Strict Rust 1.100
all-target Clippy, no-default-features, localization, helper/workflow checks,
formatting and diff checks passed. The locked 1.1.17 release passed two private
terminal runs covering application-list scrolling and terminal restoration.
Linux x86_64/ARM64 and Windows cross-checks remain blocked by missing native
cross-compilers or Windows SDK headers; those runtimes and Intel Mac were not tested.

macOS additionally lists curated developer storage: Xcode output/archives,
device support, simulator data/assets, Cargo/Gradle/npm caches, installed Rust
toolchains, Maven/pip/uv defaults, Android SDK and virtual devices. Valuable data
and installed assets are labelled separately from rebuildable caches. Absolute
named environment overrides are supported; no project search or automatic scan
is added. Linux/Windows catalogs remain unchanged.
Earlier developer-catalog validation on macOS ARM64: 1,500 native tests passed (15
existing ignores), with 17 focused cache tests, strict Rust 1.100 all-target
Clippy, no-default-features and helper/workflow checks. The locked 1.1.17
release passed two private terminal runs including developer-list scrolling.
Linux/Windows cross-checks remain blocked by missing cross-compiler/SDK tools.

The default-enabled `cache_locations` document plugin lists standard cache,
temporary and diagnostic-log locations on macOS/Linux/Windows. Opening only
checks location availability; Analyze/Analyze all explicitly start cancellable,
sequential, supervised directory-usage scans. Aliases deduplicate, apparent sizes
include hidden entries, and mount exclusions/limits/errors/cancellation remain
partial. Refresh marks retained snapshots stale; no overlapping grand total is
reported. Open targets the originating pane, Copy path uses the clipboard bridge.
No deletion, elevation, automatic scan, persistent cache or dependency was added.
Local macOS ARM64 validation: full native tests and eighteen focused cache tests
passed, including injected platform catalogs, alias/link accounting, stale owners,
worker failure labels, keyboard/mouse navigation and immutable EN/RU/custom-color
frames. The rebuilt release (1.1.17, `--locked`) passed the private cache terminal
scenario, including clipboard fallback, navigation, resize and terminal restoration.
Only the Plugins settings snapshot frames changed; default, acoustic, Note Trainer
and combined variants passed. Strict all-target Clippy passed on the configured
toolchain and Rust 1.100 (default/combined optional builds); no-default-features,
44 helper/workflow tests, formatting, local links and diff checks passed.
Linux x86_64/ARM64 cross-checks were blocked by missing cross-compilers; Windows
was blocked by missing SDK headers in the existing Ring dependency. Linux/Windows
runtime and macOS Intel checks remain unavailable. No CI workflow was started.

Follow-up cache fixes retain the previous catalog on cancelled Refresh (including
late and pre-entry cancellation), share Open eligibility across button/keyboard/
double-click actions, retain bounded startup diagnostics in Help, and explain
when the originating pane is still loading. All four original failures were
reproduced before fixing them. Local macOS ARM64 validation passed: 15 cache
regressions (including six new cases), full native tests (1,498 passed, 15 existing
ignored), localization/settings/frame tests, strict Rust 1.100 all-target Clippy
for default and combined optional builds, no-default-features checks/tests and
44 helper tests. The locked 1.1.17 release was rebuilt; the extended private
terminal suite passed twice, exercising replaced-directory rejection, refresh,
navigation, Help, clipboard fallback, resize and terminal restoration. No frame
expectations changed. Linux x86_64/ARM64 and Windows cross-checks remain blocked
by missing cross-compilers/SDK headers; those runtime checks are unavailable.
No version/dependency/configuration changes or CI runs were made.

## Changes released in 1.1.18 — optional Note Trainer

The new `note_trainer` plugin is experimental and default-disabled. Its independent
`note-trainer` feature reuses CPAL 0.17.3 without enabling acoustic transfers or
requiring music playback. Normal builds retain unavailable settings/diagnostics
without opening input devices. Listen explicitly starts the default microphone;
a two-octave piano shows a stabilized single note, octave, frequency, cents and
level. Practice offers white/black-key targets and one score per challenge.
Settings use existing drafts; exercises and audio remain session-only, with no
recordings, network use or persistent lesson data. Host-owned supervised workers,
bounded PCM/mailboxes and owner/generation checks preserve responsiveness and
reject retired results. Closing, disabling and quitting cancel capture.

The feature is included in the 1.1.18 crate but requires an explicit
`--features note-trainer` build. Separate normal and Note Trainer release outputs
preserve the default build. Hardware microphone,
instrument and platform reliability must be reported separately from synthetic
DSP, mock-worker and terminal checks; no real-device reliability is claimed.

### Historical Note Trainer implementation validation

Local validation for this change on macOS ARM64: the full native suite passed
(1,471 passed, 15 ignored). The optional feature passed its ten focused library
tests, including all 88 synthetic piano notes, harmonic fixtures, high-rate input,
noise rejection and worker lifecycle checks. Both integration tests and the
private terminal suite passed against the separate Note Trainer release binary;
the normal release binary also passed the terminal scenario, including restoration
after exit. No test opened a real microphone. EN/RU, custom colors, immutable
frames and the acoustic/Note Trainer build combinations passed their UI checks;
only the Plugins settings frames intentionally changed.

Strict all-target Clippy passed for default and combined optional builds, along
with no-default-features checks, the independent Note Trainer build without music,
helper/workflow tests, formatting and diff checks. Both locked release builds
report 1.1.17. Linux cross-checks were blocked by missing native cross-compilers;
Windows was blocked by missing SDK headers in the existing Ring dependency.
Linux/Windows runtime and real microphone/instrument checks remain pending;
no CI workflow was started.

## Changes released in 1.1.18 — extension filter picker

The existing Filename filter dialog adds Wildcard / File types modes with
multi-selection, exact native extension matching and Show/Hide selected. Counts
come from cached visible/excluded entries, respect hidden visibility and perform
no directory read. Type filtering keeps directories visible; marks and the other
pane are preserved. Clear changes only the draft; Cancel leaves the live filter.
The picker is bounded to 256 types and 4 KiB of serialized selection. Optional
session fields preserve typed filters without changing the configuration version;
archive/remote origin restoration carries them alongside the existing wildcard.
The picker ships in 1.1.18 without changing the configuration version.

### Historical extension-filter implementation validation

Local validation on macOS ARM64: the full native suite passed **1,453 tests**,
with **15 existing opt-in tests ignored**, including the core release-gate and
15 workflow-policy tests. All eight filter integration tests passed; session
coverage includes actual configuration-file round-trips and restoration. Strict
Rust 1.100 all-target Clippy, no-default-features checks, 25 no-audio tests,
44 Python helpers, documentation links, formatting and diff checks passed.
Existing frame-parity snapshots remained unchanged. The 12-test everyday terminal
suite passed against the rebuilt 1.1.17 release, including three private runtime
scenarios for history, Transfer Center and filtering with terminal restoration.
The new walkthrough asserts the originating pane separately from its unchanged
opposite pane and accounts for brief-column filename truncation.

Linux x86_64/ARM64 and Windows cross-Clippy attempts stopped in ring at missing
Linux C cross-compilers / Windows SDK headers. No Linux/Windows runtime coverage
or fresh CI result is claimed. No dependencies or version changes, publication,
commit, push or workflow run were added.

## Changes released in 1.1.17 — DOSBox-X detection

The installed macOS DOSBox-X 2026.10.01 prints a valid version banner but returns
exit code 1 for both version flags. DN previously discarded that output; normal
DOS launch retained an unverified-name fallback, while Windows 9x correctly
required verified DOSBox-X and misleadingly reported a missing installation.
Version queries now accept code 1 only with a numbered DOSBox-X banner. Other
exit codes, signals, help failures and unversioned errors retain their failure
behavior. Windows 9x probes retain the original verification cause and executable
path, with localized context/advice, instead of dropping them into an install-only
message. Explicit and automatic verification passed against the installed Mac
bundle without booting a guest or accessing a user disk image. The correction is
included in the published 1.1.17 crate; the existing 1.1.16 crate is unchanged.

### Local release validation and coverage

The DOSBox-X regression failed before the fix. Initial patch validation passed
31 DOS tests and 19 affected plugin/localization tests against a local 1.1.16
build. During 1.1.17 preparation on macOS ARM64, the full native suite passed **1,443 tests**, with **15 opt-in tests
ignored**. Strict Rust 1.100 all-target Clippy passed with default and acoustic
features; the no-audio CI suites passed 17 tests and acoustic-enabled UI suites
passed 28. All 44 Python release/packaging helpers, workflow-policy tests,
formatting and diff checks passed. These are local results, not a verified
five-platform GitHub CI run.

The locked release rebuild reports `Directory Navigator 1.1.17`. All 16 launcher
terminal tests passed against that binary, including a mock DOSBox-X returning 1
for its version query and terminal restoration. The opt-in installed-emulator
test passed for both explicit and automatic discovery of DOSBox-X 2026.10.01 on
this Mac. No user disk image was accessed or Windows guest booted.

`cargo publish --dry-run --locked --allow-dirty` and
`cargo package --locked --allow-dirty` passed while only the reviewed manifest and
lockfile version bump was uncommitted. The archive contained **498 files** and
was checked for the current fix and regression test. After that bump was
committed, actual publication used clean source and `cargo publish --locked`.

Linux x86_64/ARM64 and Windows whole-program cross-checks stopped in ring at
missing Linux C cross-compilers / Windows SDK headers on this Mac. They are not
cross-build passes. Linux/Windows runtime checks remain unavailable; no new CI
result is claimed and no workflow was triggered during preparation/publication.

## Historical 1.1.16 implementation and validation

The following features shipped in 1.1.16 and remain in 1.1.17. Records describe
implementation-stage checks against local 1.1.15 builds. References to work being
unreleased or to no publication occurring describe those stages only.

### Recent-window visual polish

The layout audit reproduced clipped Russian Video Merge buttons and long Windows
image names hiding profile details. Video Merge source/footer actions now use
shared translated button sizing; Test speed has space for both focus markers.
Display-only source names/parent paths and DOS saved-image captions preserve whole
grapheme clusters and useful suffixes, with edition/RAM retained. Browse captions
are translated in Russian. Source paths, input values, settings transactions and
worker/transfer behavior are unchanged. About's top logo gap and Transfer Center's
existing shadow reservation passed the audit and retain their layouts.
No dependencies, configuration/version changes, commits or publication are added.

Local validation on macOS ARM64 passed: the full native run (1,441 tests,
14 existing opt-in tests ignored), focused layout/state/Unicode regressions,
Rust 1.100 all-target Clippy with default/acoustic features, no-default-features
checking and its CI test suites, 28 acoustic-enabled UI tests, 44 Python helpers,
workflow policy, formatting and diff checks. Existing frame-parity expectations
passed unchanged. The locked release rebuild reports 1.1.15; all three private
release-terminal suites passed (74 tests, four existing opt-in tests ignored),
covering About, DOS settings, Video Merge and Transfer Center with restoration.
Linux x86_64/ARM64 and Windows cross-checks stopped in ring at missing C
cross-compilers / Windows SDK headers on this Mac; no native runtime coverage
there or new CI result is claimed. No workflow, publication or upload was run.

### Portable image viewer

F3 disk-file viewing detects PNG, JPEG and WebP, decodes in bounded owned workers,
and prepares portable colored-cell images through the existing viewer/native
composition. Fit/100%, zoom, pan, transient rotation, alpha checkerboard and an
ASCII fallback retain DN controls and terminal color conversion, including Linux
tty. Image decoding is limited to 64 MiB input, 33,554,432 pixels and 32,768 pixels
per side. Only the first frame is displayed. Enter associations, explicit text/hex,
Quick View and archive previews retain their behavior. No terminal graphics
protocols, image editing, new configuration fields or version changes are added.
The `image` dependency enables only PNG/JPEG/WebP codecs.

Reduced previews now use alpha-aware, area-filtered mipmaps prepared in the
decoding worker, retaining bounded viewport sampling and cancellation. Native
read-only terminal pixel measurements correct non-console cell proportions where
available; missing/invalid measurements retain the 1:2 estimate. Measurements
run only at startup, resize and terminal resume. Real Linux consoles retain the
existing color/font fallback. No graphics protocol, dependency, setting or
version change is introduced by this quality correction.

The quality correction reproduced the skipped-pixel aliasing before the fix and
passed its checkerboard, alpha, odd-edge, rotation and cell-metric regressions.
The full native suite then passed on macOS ARM64, along with Rust 1.100 all-target
Clippy, focused localization/menu/workflow tests, no-default-features, packaging
helpers, formatting and diff checks. The rebuilt 1.1.15 executable passed image
interaction and terminal-output restoration scenarios in private PTYs. Actual
font proportions on other terminals and Linux/Windows runtime checks remain
unverified; their whole-DN cross-checks still lack native C toolchains/SDK headers.

Local macOS ARM64 validation covered all native test targets. The full run exposed
a DOS walkthrough assumption about installed-emulator ordering; that test was
corrected, its entire suite passed on rerun, and the scenario passed again against
the release executable. All other native targets passed in the full run. Focused
image/EXIF/limit/TTY-color, EN/RU, menu and workflow tests, Rust 1.100 all-target
Clippy, no-default-features, packaging helpers, formatting and diff checks passed.
The locked release build reports 1.1.15; its private image-terminal walkthrough
covered zoom, pan, rotation, ASCII fallback, resizing and terminal restoration.
The selected image decoder dependency independently cross-checked for Linux
x86_64/ARM64 and Windows x86_64. Whole-DN cross-checks stopped in an existing
dependency at missing Linux C cross-compilers / Windows SDK headers. Real Linux
tty colors/fonts and Linux/Windows runtime behavior remain untested here. No CI
run or publication was performed.

### DOS window resolution

Ordinary DOS settings now include Automatic (inherited) and six fixed initial
window sizes, from 640x480 to 1920x1080. The private configuration fragment uses
Staging 0.83+'s `window_size` and older/classic/X `windowresolution`; unknown
Staging versions reject explicit sizing. Renderer, fullscreen resolution and
DOS video modes are unchanged. Surface-renderer and DPI/aspect limitations are
explained in EN/RU. Nested drafts, reset and normal saving include the optional
preference without a configuration-version or application-version change.

Local follow-up validation: 29 DOS unit tests and the complete affected
experimental-plugin, configuration, localization, floating-window and workflow
policy suites passed. Strict Rust 1.100 all-target Clippy passed with default
and acoustic features, along with no-default-features checking and 44 helper
tests. Installed DOSBox-X 2026.10.01 on macOS ARM64 ran a private DOS program
successfully with an explicit 800x600 OpenGL window setting; this smoke check
is not a pixel-geometry guarantee. Linux/Windows runtime and other emulator
runtime checks remain unavailable. The full native run recorded under mounting
below predates this resolution addition; it was not rerun for this narrow change.
Release was rebuilt and verified as 1.1.15; all 16 launcher terminal scenarios
passed against it, including resolution selection, generated configuration and
terminal restoration. Formatting and diff checks passed. No CI was triggered.

### Extra DOS drive

Ordinary DOS launches now optionally share DN Temp Drive or a real folder as
D:–X:, through an owned DOS settings page and folder-tree picker. Off remains the
default. The host resolves/checks directory identities on its worker, creates a
missing persistent Temp Drive only on launch, and preserves data on emulator exit.
The child uses the selected native working directory and `MOUNT <letter> .`,
which was verified to avoid a reproduced DOSBox-X Cyrillic-root conversion issue.
The program's absolute argument remains unchanged; its directory stays C:.
Relative user autoexec paths resolve from the shared folder. Windows 9x booting
is unchanged. No new dependencies, version bump or configuration migration.

Local mounting validation on macOS ARM64: all 28 DOS unit tests and the
experimental-plugin/Temp Drive suites passed; all 16 launcher terminal scenarios
passed against the rebuilt 1.1.15 release, including mounted-folder launch and
terminal restoration. Installed DOSBox-X 2026.10.01 also ran a private DOS program
that wrote through the extra drive under a Cyrillic host folder. Classic DOSBox
and Staging argument handling is covered by mocks, not new emulator runtime
tests. Linux x86_64/ARM64 and Windows cross-checks stopped in `ring` because this
Mac lacks their native C compilers/Windows SDK; runtime checks there remain
unavailable. No CI workflow was run.

The complete native run passed (1,434 tests; 14 existing opt-in tests ignored).
Rust 1.100 all-target Clippy passed for default and acoustic-enabled builds;
no-default-features checking, formatting, all 44 Python helpers, the 15 workflow
policy tests, local documentation links and `git diff --check` also passed.

### Windows 9x saved-image profiles

The DOS launcher now has a saved-image selector and a separate Windows 9x
settings page. Up to 32 image profiles retain individual edition, RAM, DOSBox-X
path and mouse/sound/fullscreen/Voodoo settings. Explicit Save profile uses the
locked atomic configuration store immediately, including when save-on-exit is off,
without persisting unrelated live drafts. The old single-image record is retained.
Remove profile deletes only its configuration entry. Boot Windows has moved to
the main launcher and uses the selected saved profile; editing does not boot.
The existing DOSBox-X image checks, native arguments, cancellation, ownership,
private-fragment lifetime and normal DOS behavior remain. No dependencies,
configuration-version change or DN-version bump. Actual Windows guest boot and
Linux/Windows runtime verification remain unavailable on this Mac.

Local macOS ARM64 validation passed: full native suite, focused profile/configuration
and EN/RU tests, Rust 1.100 all-target Clippy (default and acoustic-feature builds),
no-default-features check, 44 Python helper tests, workflow policy, formatting and
diff checks. The locked release rebuild reports 1.1.15. All 15 release launcher
terminal scenarios pass, including saving profiles, restart loading, per-image RAM,
booting from the main launcher and terminal restoration. Linux ARM64/x86_64 and
Windows cross-checks remain blocked by missing cross-C compilers/Windows SDK
headers while building ring; no native runtime coverage is claimed for them.

### Shared DOS settings

The opt-in experimental DOS launcher adds one shared CPU/memory/display profile,
with inherited defaults and nested draft OK/Cancel. Explicit settings are loaded
through a private per-launch fragment after emulator user settings; user/game
configuration files are not edited. CPU keys are adapted to classic DOSBox,
DOSBox-X and pre/post-0.82 Staging. Unknown Staging CPU dialects report an error.
Fragment ownership follows the external process; detached live processes retain
it for OS temporary cleanup. Existing command-history/comparison/transfer work is
preserved, with no DN/configuration version or dependency change.

Local macOS ARM64 validation covers typed profiles, configuration round trips,
nested drafts, EN/RU layouts, immutable frames and portable mock-emulator fragment
lifetime/cleanup. Five DOS scenarios passed against the rebuilt 1.1.15 release
binary in private terminals, including profile checking, generated overrides and
terminal restoration. Rust 1.100 core-release checks and all-target Clippy,
the full native suite, no-default-features, packaging helpers, workflow-policy,
formatting and diff checks passed. Existing opt-in tests remained ignored.
Linux x86_64/ARM64 cross-checks remain blocked by missing native cross-compilers;
Windows cross-checks remain blocked by missing SDK headers in a dependency.
No real emulator/game or Linux/Windows runtime testing, publication or CI run was
performed for this change.

### Everyday-usability work

The checkout adds opt-in plain-text command history beside the actual configuration,
with bounded background delta writes, locked merging, Cancel-first clearing and
independent data saving. Comparison reports add per-window filters and refresh of
captured roots, retaining stale snapshots while scanning. Transfer Center retains
typed local destination summaries and adds Open destination / Copy details;
Continue queued starts waiting jobs without retrying failures.

At implementation time these changes retained DN 1.1.15; they shipped in 1.1.16.
Local validation on macOS ARM64 covered every native test target. Stale transfer
readiness and System Setup/Commands History frame expectations were corrected;
the affected native suites passed on rerun. Only the 32 intentionally changed
System Setup/history frames were updated; the other 288 parity frames stayed fixed.
The Rust 1.100 deterministic release gate, all-target Clippy, no-default-features
check, helper/workflow checks, formatting and diff checks passed. The locked release
build reports 1.1.15. Private release-terminal scenarios covered history restart
and recall, comparison filtering/refresh, and transfer destination/details actions,
including terminal restoration.

Linux x86_64/ARM64 cross-checks stopped at missing native C cross-compilers;
Windows cross-checks stopped at missing SDK headers in a dependency. No Linux or
Windows runtime validation or GitHub CI run was performed for these changes.
Historical counts below are not fresh coverage.

## Changes released in 1.1.15

### Directory comparison and plugin diagnostics

The existing quick directory comparison remains available. Its Report action opens
a read-only recursive byte comparison with native paths, hidden entries, bounded
background work, cancellation, explicit partial results and pane navigation.
The report does not synchronize files, change marks or persist results.
Utilities → Plugin diagnostics reuses the information document and existing bounded
DOS/FFmpeg version probes. It reports plugin/build state and setup guidance without
opening devices or starting receivers. Hardware/device availability is explicitly
unprobed. These tools added no dependencies or configuration migration.

### Clearer requirements and destination errors

DOS launcher and Video Merge distinguish unchecked tools from failed checks and
show the relevant discovery/settings actions. Video Merge Help retains tool-check
causes and configured paths. Bluetooth shows platform setup requirements and
reports an empty paired-device list without claiming an adapter failure. APK
Workshop explains optional ADB/signing dependencies and distinguishes configured
paths from verified tools. Audio-disabled Music Player windows explain the required
build; Remote connections identifies the optional OpenSSH terminal requirement.
These notices add no startup probes or changes to plugin defaults.

Archive extraction now accepts real destination folders reached through ancestor
aliases such as macOS's `/Volumes/Macintosh HD/...`. It pins the resolved path,
checks for changed destinations and still rejects a linked final destination.
Other users of the shared strict destination guard retain their prior policy.
Failed system opens of recognized DOS programs explain the DOSBox requirement and
launcher settings while preserving the original cause and explicit opening rules.

### Shared workers and Bluetooth Transfer Center integration

Video Merge and Bluetooth use a bounded, nonblocking worker supervisor. Bluetooth
send queues and accepted incoming files belong to Transfer Center; closing
Bluetooth stops new offers while accepted work continues. Per-file approval stays
in Bluetooth, and replacement/cancellation belong to Transfer Center. Queued
receivers retain the negotiated decision timeout. Lost final receipts remain
explicitly unconfirmed, and completed publications survive cancellation.

### DOS launcher compatibility

The launcher supports DOSBox Staging, DOSBox-X and classic DOSBox. Find emulators
builds a selectable installed list; automatic selection prefers that order.
Discovery includes native installation locations and Linux exported Snap/Flatpak
launchers. Variant-specific arguments retain global settings while preventing
automatic game-local configuration loading.
Check DOSBox verifies an unsaved path draft without committing it. Launch errors
include bounded stdout/stderr diagnostics in owned dialogs and the launcher;
inactive failures retain their result without stealing focus. Native arguments,
source identity checks and default-disabled behavior remain intact.

### One-way acoustic experiment

Acoustic protocol 2 replaces bidirectional pairing/acknowledgements with an
output-only sender and input-only receiver. Numbered encrypted blocks repeat in
a carousel; receivers collect missing blocks without transmitting. Session-only
passphrases use Argon2id and XChaCha20-Poly1305. Text/single-file limits are 1 MiB,
with beneficial compression, three audible speeds, finite/continuous repeats,
playback estimates and bounded progress. Streaming WAV/RF64 export and recorded
WAV import need no audio devices. Only authenticated complete data reaches local
review and guarded file publication. The sender cannot confirm delivery.
Protocol 2 is incompatible with the previous bidirectional mode. Historical
Noise/SAS results below concern the replaced protocol, not the current one.

### Validation and release workflows

Full native suites passed during feature validation on macOS ARM64. Following the
final CI corrections, the focused release gate passed **644 tests**, the workflow
policy suite passed **15 tests** including LF/CRLF/mixed-line-ending mutations,
and the Python release/packaging helpers passed **44 tests**. Rust **1.100.0**
all-target Clippy with warnings denied passed; preparation also included default,
audio-disabled and optional-acoustic checks, formatting and diff checks.
The normal release was rebuilt with `cargo build --release --locked` and reported
`Directory Navigator 1.1.15`.

The reported Clippy failures were fixed with iterator-based panel setup and a
Unix-only guard for the DOS test helper, matching its existing callers. No warning
suppression or test removal was used. The comparison PTY test now checks actual
manager focus rather than cursor visibility beneath a retained floating report,
then opens the selected file in F3. Its containing terminal suite passed three
consecutive release-binary runs without retries or longer timeouts, including
terminal restoration. Additional private terminal scenarios covered extraction
through a volume alias and missing-tool guidance.

Both release workflows are manual-only. **Build unified release** retains strict
all-target Clippy, library/core safety tests, no-audio checks, builds and package
verification; Intel macOS keeps its lighter build/CLI smoke coverage. It creates
an unpublished GitHub draft only after all required jobs pass.
**Unified Release Full Tests** runs the complete Clippy/test suite on all five
platforms, including Intel, and saves artifacts only, with read-only permissions.
The complete UI/PTY suites remain available there and in other manual full-check
workflows; they no longer gate normal unified releases.

`cargo package --list --locked`, `cargo package --locked` and
`cargo publish --locked --dry-run` passed before publication. The final archive
contained **486 files**, including required sources, assets, notices and the new
workflow, while excluding build/reference outputs. No source or version changes
were made during publication.

### Historical 1.1.15 validation boundaries

A complete successful five-platform 1.1.15 CI run has **not** been verified here.
Reported CI failures and their local corrections are distinct from a green CI
matrix. Whole-program Linux x86_64/ARM64 cross-checks stopped in dependencies
because Linux C cross-compilers are missing on this Mac; Windows checking stopped
at missing SDK headers. These attempts are not application cross-build passes or
native runtime coverage. No workflows were triggered during this work.
Real Linux desktop/DOSBox execution, two-device Bluetooth exchange and physical
speaker/microphone acoustic reliability remain unverified here. Private mock,
protocol, waveform and PTY tests do not establish that hardware coverage.

## Historical implementation and validation

The records below predate the published 1.1.15 state above. Their versions, counts,
platform claims and references to then-unreleased work are historical evidence,
not fresh coverage or current feature boundaries.

### Bluetooth transfers — implementation history before 1.1.14

Initially added an opt-in Bluetooth transfers document for queued regular files between DN
instances. Native adapters use IOBluetooth on macOS, BlueZ/system D-Bus on Linux
and Bluetooth Classic/Winsock on Windows. OBEX framing is shared; a private DN
service UUID avoids selecting the operating system's unrelated file receiver.
Per-file approval precedes guarded destination-side staging/publication. The
session queue is bounded to 256 files, each below 4 GiB. Folders, links, phone
interoperability, resume and persistent queues are outside this milestone.
Acoustic remains separate and absent from default builds. Real two-device radio
interoperability remains unverified here; private-stream/UI tests and isolated
adapter cross-checks must not be described as hardware coverage.

Local validation (2026-11-15): the native suite passed 1,315 tests with 14 existing
hardware/tool-dependent skips. Final Bluetooth-focused tests were repeated after
lifecycle/completion review. Native and Intel macOS all-target Clippy, default and
optional-acoustic presentation checks, no-default-features, 44 helper tests and
workflow-policy checks passed. The normal 1.1.13 release was rebuilt and its EN/RU
Bluetooth queue/help/resize/close scenarios passed in a real PTY with terminal
restoration; no radio was enabled by these tests. Isolated native-adapter Clippy
passed for Windows x64 and Linux x64/ARM64 using real Rust platform bindings.
Whole-program Linux/Windows cross-checks remain blocked by missing Linux C cross
compilers / Windows SDK headers in this Mac environment. No two-device Bluetooth
hardware exchange or Linux/Windows runtime execution was available. Normal builds
still exclude Acoustic's optional ggwave/snow dependencies; CI was not triggered.

The follow-up CI audit made Windows Bluetooth enumeration a lazy, System32-only
load of `bthprops.cpl`, so an absent Bluetooth component cannot become a startup
requirement. Enumeration handles and the loaded library have owned cleanup. Two
Windows-only regression tests cover a missing library and missing exports; they
were cross-compiled with Clippy, not executed on this Mac. Generated Windows
adapter IR contains runtime export lookup rather than direct BluetoothFind
imports (this is not a final-PE/import-table or Windows runtime test). Linux's
locked graph uses zbus without libdbus-sys, and neither Linux nor Windows includes
the macOS Bluetooth crate or Acoustic dependencies by default. Native Bluetooth,
settings, localization, no-audio test targets, workflow policy and 44 helpers passed;
the normal release was rebuilt and its Bluetooth PTY scenario passed. Full
Linux/Windows cross-build and hardware limitations above still apply. No workflow
was started and no publication was performed.

Pre-release Bluetooth review now explicitly requests an automatically allocated
RFCOMM channel for the custom BlueZ server profile. macOS opens channels
asynchronously and sends MTU-bounded buffers through the non-sleeping native write
API, avoiding an asynchronous borrowed-buffer lifetime across cancellation.
Negotiated decision keepalives cover one ten-minute approval/replacement budget;
legacy peers retain one 110-second budget. Ambiguous final-write/receipt failures
remain unconfirmed, cancellation retains its stopped status, and session-close
errors after file receipts are warnings. Disconnected workers clear pending
controls and retire their input generation. Real-radio and full Linux/Windows
build limitations above remain; these changes do not establish hardware coverage.

Validation for this review: the full native suite passed 1318 tests with 14 existing
skips; the final ten Bluetooth-focused tests passed after the cancellation-outcome
adjustment. Native/Intel all-target Clippy, no-default-features, no-audio player
and settings tests, 44 helper tests, and workflow policy checks passed. Isolated
Linux x64/ARM64 and Windows x64 adapters, including their tests, passed Clippy;
this is not a complete application cross-build or native execution. Release
1.1.13 was rebuilt and its EN/RU Bluetooth PTY scenario passed with terminal
restoration. No real Bluetooth device exchange was available; no CI was run.

### Remote-pane polish — historical implementation

Remote panes retain cached listings after failed or cancelled navigation. A shared
Panel reconnect action requests credentials again for the captured session and
retains current directory, filter, selection and scroll where valid. Connection
health distinguishes transport failures from path/access errors; accepted jobs
are never automatically replayed. Status reflects observed operations, not a
heartbeat. No credentials are persisted or version/configuration changes made.

Local validation on macOS ARM64: full native suite, native/Intel all-target
Clippy, no-default-features check, 44 packaging/helper tests and workflow-policy
tests passed. Release 1.1.13 was rebuilt; the private FTP disconnect/reconnect
terminal scenario passed repeatedly, including terminal restoration. Linux and
Windows runtime checks remain unavailable here; cross-checks stop at missing
Linux C cross-compilers and Windows SDK headers, respectively. CI was not run.

### Video Merge — implementation history before 1.1.14

Added a default-disabled experimental video-merging plugin using separately
installed FFmpeg/FFprobe on macOS/Linux/Windows. It captures local files/folders,
orders sources, excludes exact duplicates, offers compatible stream copy or
H.264/H.265 conversion and an optional privacy-limited timeline CSV. Output uses
shared guarded publication, cancellation and explicit replacement approval.
Mixed HDR/10-bit inputs now convert automatically to SDR BT.709 with a nonblocking
notice; compatible stream copy retains HDR. Persistent resume caches remain outside
this milestone.
See the [guide](docs/USER_GUIDE.md#video-merge).

Faster-processing and timing follow-up:

- Settings now uses one readable Processing list, Match source controls and an
  Advanced page. Discovery runs independently of Analyze and refreshes an open
  settings draft when results arrive. Explicit choices survive failed refreshes.
- Automatic preserves compatible stream copy, otherwise prefers verified hardware
  H.264, with a visible software fallback explanation before Start. VideoToolbox
  probes/encoding prohibit software fallback. Capabilities are session-only and
  tied to both executable identities; output dimensions are checked before Start.
- Typed FFmpeg progress feeds monotonic elapsed time, conversion remaining and
  retained completion/cancellation/failure time. Waiting, joining and validation
  are distinct; painting never reads clocks or performs I/O.
- Test speed uses private bounded samples through the real conversion pipeline.
  On this Mac, generated two-second 4K/60 HLG samples measured approximately
  **0.53× software / 0.72× Apple hardware**; 1080p/30 measured **2.23× / 2.43×**.
  These are simple synthetic clips, not forecasts for user footage. Apple H.264
  and H.265 hardware probes succeeded. HDR tone mapping remains CPU-based.
- The rebuilt **1.1.13** passed the release terminal suite (**11 tests**), including
  discovery before Analyze, explicit Apple hardware selection, private speed
  testing, mixed HDR/SDR merging, final duration, settings cancellation, resize
  and terminal restoration. No version/configuration change or dependency added.

Historical local follow-up validation: **1,277 native tests passed, 14 opt-in tests
ignored**, with the real video/media fixtures exercised separately. Native and
macOS Intel all-target Clippy, no-default-features, 44 Python helper tests,
13 workflow-policy tests, formatting and diff checks passed. Linux ARM64/x86_64
cross-checks remain blocked by absent native C cross compilers; Windows checking
is blocked by missing SDK headers in `ring`. No Linux/Windows runtime test or CI
run is claimed for this follow-up. The application release remains **1.1.13**.

Initial Video Merge validation, recorded before the faster-processing follow-up
and separate from published release CI and the older experimental results below:

- The full default-feature native suite passed **1,273 tests**, with **13 ignored**.
  Focused final checks also cover configuration-save rejection, owned close
  confirmation, stale requests, source changes, process cancellation/capture bounds,
  keyboard settings/confirmation controls, mouse-wheel source navigation,
  and EN/RU immutable frames. The additional ignores are explicit subprocess/media
  fixtures; real FFmpeg validation was run separately rather than required in CI.
- Installed FFmpeg/FFprobe passed private H.264 stream-copy, H.264/H.265 conversion,
  exact fractional FPS, anamorphic display scaling, mixed audio/silence,
  mixed HLG/PQ HDR-to-SDR and 10-bit SDR conversion, compatible HDR remuxing,
  neutral-color output checks, duplicate exclusion, CSV, malformed
  media, cancellation and cleanup scenarios. Hardware encoders were not exercised.
- The rebuilt **1.1.13** release passed the private terminal suite: **11 tests**,
  including real mixed HDR/SDR folder analysis/merge, settings/picker cancellation,
  resize and restoration.
- Native default/acoustic all-target Clippy with warnings denied, no-default-features
  checks, focused no-audio plugin tests, default/acoustic settings snapshots,
  **44** Python helper tests and **13** workflow-policy tests passed, along with
  formatting and diff checks. Only the intentional Plugins-settings frames changed.
- macOS Intel all-target Clippy passed through the installed cross toolchain.
  Linux ARM64/x86_64 cross-checks could not complete because their native C cross
  compilers are absent; Windows checking was blocked by missing SDK headers.
  Actual runtime coverage is macOS ARM64 only. No workflows or publication ran.

### DOS and Acoustic — implementation history before 1.1.14

DOSBox Staging launching and 1 KiB acoustic transfers are experimental plugins,
both disabled by default. The `acoustic` build feature is also off by default and
independent of music playback. Neither plugin starts devices/processes/networking
merely by being enabled. See the [guide](docs/USER_GUIDE.md#experimental-dos-and-acoustic-plugins).
Local validation for this unreleased work (separate from published 1.1.13 CI):

- Full native suites passed: **1,251 tests** with default features and **1,269**
  with `acoustic`; each run retained nine existing environment/hardware ignores.
  The acoustic suite covers framing, synthetic waveforms, Noise/SAS approval,
  retries, duplicate suppression, mid-payload cancellation, file publication,
  lost receipts, clipboard generations, window reopening and music pause/resume.
- All-target Clippy with warnings denied passed for macOS ARM64 natively and
  macOS Intel, Linux ARM64/x86_64 and Windows x86_64 through available cross
  toolchains. Default native Clippy also passed. No-default-features checks and
  acoustic-without-music checks passed; dependency graphs confirmed the feature
  separation. Python packaging/release/workflow helpers passed **44 tests**;
  the Rust workflow-policy suite passed **13**. Formatting and diff checks passed.
- Both locked release builds report `Directory Navigator 1.1.13`: normal
  `target/release/dn` and optional `target/acoustic-release/release/dn`.
  macOS ARM64 release PTY walkthroughs passed for configuration cancellation,
  literal Unicode/metacharacter DOS arguments, file capture, text mode, resize
  and terminal restoration. These use a private DOS mock and do not open audio
  devices. EN/RU, custom colors and shrink/restore have headless coverage.
- No installed DOSBox Staging/game or real speaker/microphone transfer was
  exercised. Two-device acoustic reliability is **unverified**. Linux and Windows
  runtime checks remain pending; cross-compilation is not runtime evidence.
  CI was not run. The manual Rust-check workflow now checks the optional feature;
  unified-release Intel validation remains unchanged and intentionally lighter.

### Nearby improvements in 1.1.13

- **Send text…** shares links and multiline Unicode text up to **64 KiB UTF-8**.
  The receiver approves the offer, previews the text and explicitly chooses
  **Copy / Dismiss**. There is no automatic clipboard change or URL opening.
  Console sessions retain the internal clipboard fallback; drafts and previews
  are session-only. A receipt confirms retention by the other DN, not copying;
  lost receipts leave delivery unconfirmed. File transfers remain compatible
  through separate file, connection-test and text protocol identifiers.
- **Test connection** verifies encrypted reachability and bilateral eight-digit
  pairing without selecting or sending files. Session-only nicknames and
  **Device info…** expose the public identity and local interfaces/addresses;
  anonymous default names contain no username or hostname.
- **Refresh** and automatic interface monitoring handle newly available local
  interfaces, including VM interfaces, while retaining session identity/trust.
  Rebinding waits during pairing or queued/active peer transfers. Manual cards
  retain eligible addresses and translate IPv6 link-local scopes locally.
  Status distinguishes absent/filtered announcements, discovery/binding errors
  and connection timeouts. Dismissing text releases Busy and restores parent
  controls together.

See the [Nearby guide](docs/USER_GUIDE.md#nearby-dn-transfers) for controls,
approval, LAN restrictions and delivery guarantees.

### 1.1.13 publication and validation

- `cargo publish --locked` succeeded from a clean checkout. The crates.io API
  confirms 1.1.13 is published and not yanked. Package preparation and the publish
  dry run verified 442 packaged files and compiled the packaged sources. Source,
  locales, documentation and licenses were included; generated archives, build
  products and credential files were excluded. The release executable reports
  `Directory Navigator 1.1.13`. Cargo publication did not push Git or start CI.
- The completed [1.1.13 unified release run](https://github.com/deemoun/Directory-Navigator/actions/runs/43507140947)
  succeeded for commit `a0318bf502ed85460a7ab03f46a4a92680350f31`.
  macOS ARM64, Windows x86_64 and Linux ARM64/x86_64 passed formatting,
  all-target Clippy with warnings denied, full tests, no-audio tests, release
  builds and version/package checks. Intel macOS passed formatting, its release
  build, CLI version/help smoke checks and packaging; Clippy/full/no-audio tests
  were intentionally skipped in this unified workflow. All five artifacts and
  the final release job passed. The separate Build all platforms workflow still
  retains full Intel tests. These existing results were inspected read-only.
- The [earlier 1.1.13 run](https://github.com/deemoun/Directory-Navigator/actions/runs/43494695128)
  reached the approximately 45-minute Intel job limit during release compilation
  after its preceding checks; it was cancelled, not a reported test assertion
  failure. The successful run above includes the lighter Intel workflow.
- Local application preparation passed **1,230 native tests**, with nine
  environment/hardware-dependent tests ignored, plus five-target all-target
  Clippy, no-default-features, no-audio plugin tests, helpers and workflow-policy
  checks. These are recorded preparation results, not a fresh full-suite count
  for this documentation edit. The current workflow-policy suite has 13 tests;
  the Python helper suite has 44, including release/packaging safeguards.
- Five rebuilt-release Nearby terminal scenarios passed on this Mac: EN/RU
  composition, connection testing, receipt-confirmed file delivery, text
  approval/preview/copy, multiline paste into a private unsaved editor, window
  interaction and terminal restoration. Protocol tests cover bounds, malformed
  UTF-8, cancellation, stale owners/clipboard reads, old file-only peers and lost
  receipts. Desktop clipboard results were injected; terminal tests used the
  internal fallback without overwriting the real desktop clipboard.
- Same-host/loopback tests and CI are distinct from actual two-machine LAN/VM
  testing. Physical multicast discovery previously timed out on this host;
  actual UTM host–guest, physical IPv6 and real desktop clipboard checks remain
  pending. No firewall cause is inferred. Native CI tests and CLI execution do
  not establish hardware/audio or real-console coverage.

This documentation refresh re-ran all 13 workflow-policy tests and 44 Python
helper tests successfully, checked local Markdown links/anchors and passed
`git diff --check`. Application sources were unchanged, so no release rebuild was
needed; no commit, push, publication or CI run was performed by this refresh.

### 1.1.13 text sharing — historical development validation

Nearby adds a session-only multiline composer and explicit accept/preview/copy
flow for links and text, bounded to 64 KiB UTF-8. A separate text ALPN preserves
file/test protocol compatibility. No clipboard changes or URL opening happen
automatically; terminal-only sessions retain the internal clipboard. Drafts and
previews are not persisted. Delivery receipts follow live-owner retention; a
missing receipt is unconfirmed delivery. No dependencies/configuration change.

Local validation for text sharing: 1,230 native tests passed, with nine
hardware/environment-dependent tests ignored. Five-target all-target Clippy
(macOS ARM64/Intel, Linux ARM64/x86-64, Windows x86-64), no-default-features,
no-audio plugin tests, 44 Python helpers and workflow-policy checks passed.
The locked release rebuild reports 1.1.13. All five Nearby release terminal
scenarios passed, including EN/RU composition, no-file pairing, file transfer,
text approval/preview, explicit internal-clipboard copying and multiline paste
into a private unsaved editor, with terminal restoration. Protocol regressions
also cover malformed/oversized input, cancelled approval, old file-only peers,
lost receipts and stale clipboard targets. Dismissing a preview publishes the
released Busy state with its restored parent controls.

These are local macOS/same-host tests and cross-compilation, not two-machine or
Linux/Windows runtime evidence. A real desktop clipboard was not overwritten;
terminal scenarios use the internal fallback and clipboard results are tested by
injection. Earlier multicast/UTM limitations remain. No dependency/configuration
change occurred; no commit, push, publication or CI run was performed during that
development stage.

### 1.1.13 connection tests and device names — historical development validation

Nearby adds an explicit encrypted **Test connection** action, with bilateral
eight-digit pairing but no selection, file manifest or Transfer Center job.
An independent test ALPN preserves existing file-transfer compatibility; connection
tests require an updated peer with Receive enabled. Nicknames are explicit,
bounded and session-only, defaulting to an anonymous identity. Device info shows
the public endpoint identity and local interfaces/IP:ports without reading names
from the OS account or hostname. No new dependencies or configuration fields.

Local validation for connection tests/nicknames: the full native suite passed
(1,220 tests, eight environment-dependent tests ignored). Focused peer tests,
EN/RU immutable UI checks, no-default-features and no-audio plugin tests passed.
All-target Clippy with warnings denied passed for macOS ARM64/Intel, Linux
ARM64/x86-64 and Windows x86-64, using the available cross toolchains. All 44
packaging/release helper tests and workflow-policy tests passed. The locked
release build reports 1.1.12.

Two rebuilt DN instances on this Mac completed a no-file connection test with
matching codes and also an approved receipt-confirmed file transfer. The release
terminal walkthrough covered nickname editing, owned Device info, resize and
terminal restoration. These are same-host checks, not two-machine, UTM or
Linux/Windows runtime validation. The earlier multicast/UTM limitations below
remain unresolved. No CI run, commit, push or publication was performed.

### 1.1.13 discovery and VM interface reliability — historical development validation

Nearby now rescans active local interfaces and rebuilds changed bindings while
idle, preserving the in-memory identity and trust. Refresh during pairing or an
accepted/queued transfer is deferred. Typed discovery snapshots use owner and
network generations, with separate missing/filtered/failed discovery states.
Manual cards validate every field, retain eligible addresses and translate remote
IPv6 link-local scopes locally. Connected-LAN restrictions remain unchanged.
No new dependencies, configuration fields or application version change.

Deterministic tests cover mixed cards, scope translation, interface changes,
deferred refresh with a live encrypted stream, stale snapshots and bounded caches.
For that earlier change, the full native suite passed (1,217 tests); focused peer/UI tests and the terminal
desktop suite also passed. Five-target all-target Clippy with warnings denied,
no-default-features checks, no-audio plugin/music tests and release/workflow helpers
passed. The locked release rebuild remains version 1.1.12.

Two rebuilt instances on this Mac exercised mouse/keyboard Refresh, retained
source selection, pairing, approved receipt-confirmed delivery and terminal
restoration. The physical multicast discovery test still timed out on this host;
no firewall or multicast cause is claimed. UTM app access was not approved, so VM
startup-before/after and actual host–guest checks remain pending. Linux/Windows
runtime coverage remains unavailable; cross-compilation is not runtime validation.
No CI, commit, push or publication was performed for these local changes.
Older validation below is historical and does not establish VM/multicast coverage.

### Nearby transfers in 1.1.12 — historical development validation

The internal `nearby_transfers` plugin adds explicit, encrypted LAN sending and
receiving through Iroh 1.4.1 and iroh-mdns-address-lookup 0.6.1. It is enabled by
default but opens no network service at startup. Both peers compare a TLS-exporter
code; receiver approval and destination choice precede every transfer. Trust is
session-only. Accepted jobs use Transfer Center and guarded per-file publication;
closing the plugin stops new offers, not accepted jobs. No public discovery,
relays, port mapping, internet probes, blob storage or persisted peer identity.
See [Nearby transfers](docs/USER_GUIDE.md#nearby-dn-transfers) for limits.

The following validation was recorded during 1.1.12 development and is separate
from the published 1.1.11 matrix below. The local full native suite passed, as did the focused protocol tests,
44 packaging/release helpers, workflow policy, formatting and diff checks.
All-target Clippy with warnings denied passed on macOS ARM64 and through the
available Linux ARM64/x86_64 and Windows x86_64 cross-toolchains. The build without
default features passed; music/plugin settings tests also passed without audio.
The locked release rebuild reports 1.1.11.

Two rebuilt release instances on the same Mac paired using manual LAN details,
compared codes, approved reception and transferred a private multi-MiB Unicode-named
file with a final receipt; both terminals restored after exit. Window/help/resize
and immutable-frame checks passed. Loopback tests additionally cover folders,
empty directories, session trust, conflict choices, cancellation, changed sources
and destinations, corrupt streams, missing receipts, bounds and event overflow.

The explicit multicast discovery test timed out on this host; automatic discovery
is not runtime-verified here. Real two-machine LAN discovery, physical IPv6,
Windows/Linux runtime and packet-capture verification remain pending. No CI was
triggered, and cross-compilation is not platform runtime evidence.

### Transfer and selection fixes in 1.1.11

- Publication follows mounted-volume capabilities rather than filesystem names.
  Native capability queries or bounded private probes select exclusive rename,
  hard-link publication or exclusive-create compatibility copying. Results are
  cached by native volume identity for the current transfer; changed parents are
  revalidated. Unknown capabilities retain staging.
- New files on confirmed compatibility volumes are copied directly to exclusively
  created destinations, avoiding the previous second destination payload write.
  Read-back verification is mandatory on this path, even with Verify disk writes
  unchecked. Approved replacements still use staging and conflict checks.
- Cancellation and ordinary failures clean up incomplete output only while DN
  still owns it. Source removal retains the existing verified move/batch guards.
  Completed publications survive later failures; a crash or power loss can leave
  a new compatibility output incomplete. A directory-sync failure after
  publication retains completed output and stops source cleanup.
- Explicitly unsupported optional Unix permissions, timestamps and extended
  attributes are tolerated on macOS/Linux. Permission, read-only, space and I/O
  failures are not treated as capability evidence. An unsupported hard link does
  not disguise an invalid or ambiguous rename as justification for direct copying.
- Redundant synchronization was reduced. Payload bytes count once, publication
  retries do not inflate transfer speed, and verification has its own phase.
  Copy errors identify the failing operation and destination.
- Windows directory guards now use native volume/file IDs, with a regression
  forcing identical creation times on different directories. Timestamp equality
  is not accepted as proof of directory identity.
- Shift+arrows marks traversed pane entries, including column navigation, while
  retaining existing marks and excluding the parent row. Quick directories also
  opens entries on double-click through its existing Go To action.
- English/Russian transfer help and the guide describe the compatibility path.
  No dependencies or configuration format changed. Rust/Clippy 1.100 compatibility
  fixes simplify a windowing boolean guard and three Tetris fixture loops without
  changing behavior, assertions or warning policy.

### 1.1.11 publication and validation

- `cargo publish --locked` succeeded from a clean working tree. The crates.io API
  confirmed 1.1.11 is published and not yanked. Cargo publication itself did not
  push Git changes or trigger workflows.
- Package preparation and the publish dry run compiled the source package. Its
  428 files included transfer sources/tests, embedded fixtures, locales, guides
  and license notices; generated test outputs and build products were excluded.
  The rebuilt release executable reported `Directory Navigator 1.1.11`.
- The completed [1.1.11 release CI run](https://github.com/deemoun/Directory-Navigator/actions/runs/43354794041)
  succeeded for commit `00a3f597725c7cebd713bffdb4658666f8d95c2b`.
  All five build jobs passed formatting, all-target Clippy with warnings denied,
  tests, no-audio tests, release builds and version/package verification:
  macOS ARM64/Intel, Linux ARM64/x86_64 and Windows x86_64 MSVC. Release-helper,
  workflow-policy and complete-release-asset checks also passed. This existing
  run was inspected read-only; this documentation update did not start CI.
- Local transfer development passed the full native suite and release-terminal
  scenarios on macOS ARM64/APFS. After the final CI lint cleanup, the affected
  windowing/Tetris suites and a rebuilt-release desktop/dialog walkthrough passed.
  Terminal restoration was checked. These are preparation-stage results, not a
  newly aggregated test count for this documentation edit.
- Matching Rust 1.100 all-target Clippy checks passed locally for macOS ARM64 and
  by cross-compilation for Linux ARM64/x86_64 and Windows x86_64. Local validation
  also included no-default-features checks/tests, release helpers, workflow policy,
  formatting and diff checks. Cross-compilation is distinct from the native
  platform execution performed by the release CI jobs.
- Physical FAT32/exFAT/NTFS copy and performance checks were unavailable locally;
  macOS denied the private USB write fixture. CI success does not establish
  removable-drive performance, every filesystem/driver combination, audible
  playback or real Linux virtual-console behavior. Earlier user-reported platform
  tests remain separate historical evidence.

#### Local compatibility-path benchmark

Private APFS fixtures compared the modeled previous two-pass algorithm with
forced direct compatibility copying. Both paths verified data; times are medians
of three interleaved runs, with no timing assertions in ordinary CI tests.

| Workload | Two-pass baseline | Direct compatibility |
| --- | ---: | ---: |
| One 64 MiB file | 0.086 s | 0.046 s |
| 256 files of 4 KiB each | 3.526 s | 1.881 s |

Destination payload writes fell from two copies to one. These are local APFS
measurements, not physical USB, exFAT or NTFS throughput claims.

### Networking in 1.1.10

Network/interface snapshots have their own Utilities → Network Information
window, with an interface selector and live download/upload rates. Rates use local
interface byte counters; metadata is refreshed explicitly. Important-path snapshots
remain in System Information. A Remote connections plugin supplies independent
SFTP, FTP and explicit FTPS panes, bounded previews, private-copy editing, queued
uploads/downloads and confirmed remote file management. Profiles contain no saved secrets. Interactive
SSH hands off to installed OpenSSH. FTP publication is server-dependent; SFTP
replacement requires atomic rename support. Direct server-to-server copying and
remote session restoration remain outside this implementation. Saved profiles
support selection, editing/renaming and confirmed deletion. These capabilities
were introduced in 1.1.10 and remain available in 1.1.11.

### Directory-tree analysis in 1.1.10

- Directory tree now offers explicit background apparent-size analysis, separate
  volume capacity, per-directory bars and Name/Size sibling ordering. Hidden files
  count, directory links are not followed, and other filesystems are excluded.
  Cancellation/limits retain partial results; refresh marks intersecting snapshots
  stale. Results are tree-session-only and bounded to 20,000 directory records.

### Established stable workflows

- Multiple editor/viewer documents, movable/resizable windows, Tile and Cascade,
  shared controls and custom palette editing are implemented.
- Session restoration offers Off, Panels only (default), or Panels and documents.
  Save desktop captures the session; normal exit saves it when Save settings on
  exit is enabled. `dn --no-session` bypasses restoration for one launch. Disk
  documents reopen current contents; snapshots exclude unsaved text, passwords,
  archive-member documents, utilities, transfers and music state. Crash recovery
  separately protects dirty editor buffers.
- Large regular disk files use a streaming viewer with bounded windows, navigation
  and whole-file search. Bounded text previews retain up to 64 MiB of source,
  192 MiB of decoded text and 1,000,000 lines. The editor supports a 64 MiB Unicode
  buffer and encoded output, with 1,000,000 lines. UTF-8, UTF-16 LE/BE, CP866,
  Windows-1251, KOI8-R and Windows-1252 are supported. Formatted Markdown and PDF
  text viewing retain separate documented limits.
- Both panes browse ZIP/ZIP64, TAR/TGZ, RAR and 7z. Selected extraction and
  password prompts are implemented; RAR/7z use internal decoders. ZIP creation,
  confirmed additions/replacements, member deletion and text-member editing are
  supported through guarded staged rebuilds. Other archive formats are read-only.
- Copy, Move and extraction default to Ask before replacing. Ask supports folder
  merging and per-transfer Replace all/Skip all; explicit Refuse and Skip retain
  their non-merging rules. Save As asks before replacing. Errors distinguish
  cancellation, partial completion, retained edits and post-publication warnings.
- Parameterized F2 actions, terminal output recall, internal clipboard sharing,
  persistent Temp Drive and music playback on all three platforms are available.
  Linux virtual-console support includes GPM input, console-compatible colors
  and locale/font diagnostics; manual system setup can still be required.

### Historical 1.1.10 publication and local validation

- `cargo publish --locked` completed successfully; the crates.io API confirmed
  version 1.1.10 is published and not yanked. Publication did not push Git changes
  or trigger CI.
- Package review verified required source, embedded fixtures, locales, guides and
  license notices, with no generated test archives or build artifacts. The
  release executable reported 1.1.10, and the publish dry run compiled the package.
- Local release preparation included a complete native test run. Subsequent
  test-only CI corrections for recovery startup and paged Linux Unicode
  diagnostics were checked with deterministic regressions and their affected
  suites. Tests retain the checkpoint and console-detection assertions.
- Formatting, diff checks, release helpers, workflow policy, native all-target
  Clippy and no-default-features checks passed. Linux ARM64/x86_64 and Windows
  x86_64 MSVC all-target Clippy checks provide compilation evidence.
- Runtime and terminal-restoration checks were performed locally on macOS ARM64,
  including network selection, live loopback rates and System Information.
  Linux ARM64 runtime execution of the corrected PTY case was unavailable locally.
  These local results do not establish a successful five-platform 1.1.10 CI run.

### Local Debian packaging tooling (introduced after 1.1.10 publication)

`scripts/package_deb.py` wraps cargo-deb for native Debian/Ubuntu amd64 and arm64
builds, with locked Cargo builds, dependency/asset checks, Lintian and optional
Docker install/upgrade/remove tests. Packages and checksums stay local; no APT
repository, signing or package publication is performed automatically.
A separate dispatch-only `.github/workflows/debian.yml` builds and tests native
Ubuntu 24.04 amd64/arm64 packages, with Docker install/upgrade/remove checks,
and uploads only package/checksum Actions artifacts. It cannot create releases,
drafts or tags; adding the workflow does not execute it. This
repository tooling was added after the 1.1.10 crate publication; see the
[packaging guide](docs/DEBIAN_PACKAGING.md) for requirements and runtime validation.

### Historical 1.1.9 release evidence

- The [1.1.9 release CI run](https://github.com/deemoun/Directory-Navigator/actions/runs/42739122883)
  succeeded for commit `b02a0ee4e756857e1aaf424d429d859bba54ef8f`. Its test/build
  jobs passed on macOS ARM64/Intel, Linux ARM64/x86_64 and Windows x86_64.
  This establishes CI coverage, not verification of physical audio devices,
  real Linux virtual consoles or every desktop environment.
- Pre-publication local checks included the locked publish dry run, package
  contents/metadata, release helpers, workflow policy, formatting and targeted
  configuration/session regressions. The release executable reported 1.1.9.
  Local runtime and terminal-restoration testing was performed on macOS ARM64;
  earlier Windows/Linux cross-compilation checks were compile-time evidence.
- The user separately reported testing the platform binaries. That report is
  distinct from automated CI and the locally exercised runtime scenarios.
- Counts and platform exclusions in the historical notes below describe their
  individual development stages, not a fresh 1.1.11 validation run.

## Historical implementation and validation notes

The following notes preserve the development record. References to deferred
features, older limits, platform exclusions and test counts were accurate for
those stages and can be superseded by the current status and guide above.

### Help expand/restore control

- Removed the HelpWindow's independent native zoom glyph. DN's shared desktop
  chrome supplies the sole painted control and mouse target; maximized Help no
  longer leaves an inert second icon at the right edge. The fixed-size Welcome
  browser also hides its unsupported expand icon.
- Clamp effective Help placement before native drawing, since terminal shrink
  preparation can precede desktop geometry synchronization. This avoids reading
  cells outside the resized terminal while preserving preferred window bounds,
  topic, scroll position, links and history.
- Added regression coverage for document/modal Help zoom and restoration,
  keyboard/mouse agreement, resize/shrink/grow, parent focus and Welcome controls.
  A real-terminal workflow repeatedly clicks the painted expand/restore icons.
- macOS ARM64: 714 tests passed across 76 executables, one opt-in Trash test
  ignored; all 320 shared frame captures remain unchanged. Formatting, all-target
  Clippy with warnings denied, release, no-default-features and doc checks passed.
  All 15 debug/release terminal tests passed. Windows/Linux validation skipped.


### Editor recovery and explicit save outcomes

- Added private, versioned/checksummed crash checkpoints for all dirty editors,
  including untitled and inactive documents. The workspace-owned background
  service serializes writes, transfers and retirement cleanup; it checks dirty
  revisions about every five seconds and requests a checkpoint before shell
  handoff. Startup scanning and reading are bounded and run in the existing pool.
  Recovery uses session leases, excludes live instances, and retains claims for
  the session, including deferred entries. Source paths are lossless metadata only.
- Startup offers shared native Recover/Inspect/Discard/Later controls. Recovery
  opens a dirty untitled copy with BOM/cursor/selection retained; owned Help
  previews text without changing it. Later entries remain reachable through File.
  Invalid checkpoints have disabled restore/preview actions and remain until
  explicit discard. Unsafe directories, linked records and incomplete stages are
  never restored. On macOS/Unix, stores require private ownership/permissions.
- Checkpoints survive failed saves, cancelled quit and settings-save failures.
  Transfers delete the original only after the new copy is durable. Final exit
  waits for checkpoint work before cleanup. Failed cleanup preserves remaining
  data and permits acknowledged exit; it does not trap the user in the app.
- Editor saves now return a published snapshot separately from an optional
  durability warning. Failure before publication leaves the destination intact;
  directory-sync failure after publication updates identity while retaining dirty
  state, aborting pending close/quit and preserving recovery. Retrying an unchanged
  revision synchronizes/verifies it without another replacement. Existing Save As
  no-overwrite, identity/content checks, metadata, BOM and EOL safeguards remain.
- Recovery restores the last completed snapshot, not every final keystroke or undo
  history. Atomic compare-and-replace with uncooperative external writers remains
  outside this change. No dependencies or existing config formats were changed.
- macOS ARM64 validation: 710 tests passed across 75 executables, one existing
  opt-in Trash test ignored. New checks cover pre/post-publication faults,
  confirmation without replacement, forced process exit/interrupted staging,
  corruption, private storage/leases, inactive documents, repeated recovery,
  nested preview/focus, save/close/quit/settings failures and cleanup acknowledgement.
  All 320 shared frame captures remain unchanged. The new native recovery dialog
  is exercised in English/Russian, default/custom colors, two sizes and repeated
  immutable rendering. The 14 debug/release terminal tests include the complete
  Inspect/Later/Recover/Discard workflow and terminal restoration. Formatting,
  all-target Clippy with warnings denied, release build, no-default-features and
  documentation checks passed. Windows/Linux validation remains skipped.


### DN selection and editor/viewer commands

- Panel → Selection groups wildcard/all/invert actions with new select/unselect
  peers by extension or configured highlight-group identity. Group identity is
  independent of chosen colors; default file categories remain the fallback.
  Extension matching is case-insensitive and lossless for undecodable suffixes.
  Parent rows and directories/links are excluded from extension matching;
  filtered-out marks survive both operations. Ctrl+Plus/Minus and distinctly
  reported Ctrl+Shift+Plus/Minus retain DN's type/extension distinction. The
  submenu keeps all Panel entries reachable at the 80×25 terminal minimum.
- Editor Block adds whole-line indentation/dedentation, Unicode upper/lower/
  word capitalization and stable case-sensitive line sorting. Each operation is
  one bounded undo transaction, preserves selection direction and does not save.
  Tab indents selections; Shift+Tab unindents selections/current lines; plain
  Tab still inserts using editor preferences. Sorting preserves line terminators
  at their positions and final-newline state, refusing ambiguous blank-line moves
  that would silently fuse separate CR/LF endings. No-ops preserve clean state.
- Misc → Matching bracket / Ctrl+] supports nested parentheses, square and curly
  brackets at or immediately before the cursor. Lexer token semantics exclude
  strings/comments independently of palette or syntax visibility. Mismatched
  nesting leaves document content, undo state and cursor untouched.
- Viewer Go to / Ctrl+G / Alt+G / Mac Ctrl+O,G uses the shared owned native
  dialog/control route. Text navigation is 1-based; Hex accepts decimal or 0x
  byte offsets, highlights the exact destination and honors loaded byte limits.
  Invalid input retains the draft and scroll position. Mouse, traversal, resize,
  inactive owners and stale targets follow the existing desktop machinery.
- Reference behaviors come from original EDITOR.PAS, FVIEWER.PAS and DNHELP.HTX;
  original attribution remains in THIRD_PARTY_NOTICES.md. No dependencies,
  persistence formats, file-operation guards or other utilities were changed.
- macOS ARM64 validation: all 74 native test executables covered, with 693 tests
  passing after targeted corrections and one opt-in Trash test ignored. Added
  17 regressions plus a real-terminal block-edit/navigation workflow. Updated the
  208 intentional viewer-background/help captures; the other 112 stay unchanged.
  Localized menu mnemonics are checked, including the Selection submenu. The
  older menu mouse workflow follows its new submenu, and the highlight PTY flow
  acknowledges its final color change before resizing. Formatting, all-target
  Clippy with warnings denied, release build, no-default-features and doc checks
  passed; all 13 debug and release terminal tests passed. Windows/Linux skipped.


### Advanced Find, parameterized F2 actions and highlight groups

- Find adds literal UTF-8 content with optional case matching, metadata type,
  inclusive size bounds and inclusive UTC date bounds. Searches stay with their
  originating document, retain partial results and support New search without
  closing the tool. Content reads use bounded buffers, cancellation checks,
  no-follow regular-file opens and before/after identity/size/time validation.
  Matching lines are shown in results and revealed after editor/viewer loading;
  existing document storage/preview limits and file-operation guards remain.
- F2 definitions accept up to eight `? name "Label" "default"` prompts and
  whole-argument `{param:name}` expansion. Pane context is captured before input;
  parameter entry/Help/cancellation cannot run commands. Existing review/Run is
  preserved. Added `{other_selected}`, `{selected_list}` and
  `{other_selected_list}`. Lists are planned without filesystem changes, created
  privately only on Run, and cleaned after success, failure or nonzero exit;
  collisions retain existing files. Arguments preserve native paths and never
  acquire implicit shell parsing.
- Highlight Groups uses shared controls for five ordered enable/mask/color rules,
  global highlighting, Defaults and OK/Cancel. Semicolon-separated wildcard
  matching ignores case. Existing file-type colors remain the fallback; folders,
  links, marks and cursor colors retain priority. Explicit group foregrounds
  preserve custom panel backgrounds. Drafts/Unicode paste/Help are isolated;
  accepted rules persist as validated optional TOML v2 fields, preserving unknown
  values. Older configurations keep their previous file colors.
- Added temporary-fixture regressions for Unicode chunk boundaries, filters,
  cancellation, background ownership/match navigation, argument isolation,
  parameter snapshots, list cleanup/collisions, configuration persistence and
  palette/selection precedence. A real-terminal workflow covers all three forms,
  resize, Unicode input, reviewed-command cancellation and terminal restoration.
  Updated only the 16 intentional Highlight Groups frame captures; the other
  304 shared captures remain unchanged. Windows/Linux validation stays skipped.
- macOS ARM64 validation: all 73 native test executables passed (675 tests,
  one opt-in Trash test ignored). Formatting, all-target Clippy with warnings
  denied, release, no-default-features and doc checks passed. All 12 debug and
  release terminal tests passed. The existing held-button walkthrough now waits
  for the populated initial directory listing before sending its first command.

### Typed tool state and shared window policy

- Independent tools now store their controller payloads in dedicated typed
  document state. Modal stacks contain blocking forms/children only; tool roots
  no longer allocate hidden ModalIds or require modal-enumeration exceptions.
  Shared typed access preserves the separate Copy/Move destination picker and
  workspace forms. Utilities separate their model from modal ownership; Help
  documents own their browser directly. Requests bind to the WindowId before
  completion delivery and retire with the payload.
- All host-side document installations and explicit activation routes reconcile
  native selection through one focus transition. Reopening, close fallback,
  alias coalescing and guarded parent/quit restoration share transient-menu,
  shortcut, button-capture, layout-revision and plugin-activity cleanup.
  Background publication preserves foreground focus intent and open menus.
  Inactive plugin Activity events cannot request foreground services.
- Window presentation policy centralizes editor/viewer/tool/modal minimum sizes,
  initial maximization and title rows. Native capabilities explicitly declare
  movement, resizing, zoom and Tile/Cascade participation. Plugin declarations
  retain their own capabilities; the native host has no game-size assumption.
- The existing 320 appearance captures remain unchanged. Added regression
  coverage for typed request retirement, blocking-child lifetime, focus cleanup,
  background publication and capability enforcement. Windows/Linux validation
  remains skipped.
- Validation on macOS ARM64: all 72 native test executables passed (664 tests,
  one opt-in Trash test ignored). Formatting, all-target Clippy with warnings
  denied, release build, no-default-features and doc checks passed. All 11
  release terminal tests passed; all 320 existing appearance captures matched.

### Independent tools and consistent window switching

- Added session-owned tool documents with stable WindowIds, typed tool kinds,
  captured panel/directory contexts, native shells and ID-targeted state access.
  Existing typed controller storage treats a document's root separately from
  blocking modal children; requests bind to the document before worker delivery.
- Tree, Find/results, Sizes, archives, file information, bookmarks, histories,
  character table and system/memory information can coexist. Calculator is now
  a document plugin. Reopening activates retained state; archives/file info use
  the existing background resolved-path identity machinery. Background polling
  does not select windows; retired owners drop pending reads.
- Native geometry governs activation and z-order. Added stable next/previous
  cycling (Alt+F6/Alt+Shift+F6, distinct Ctrl+Tab encodings), shared menu/window
  actions and an independent-tool status bar. Menus remain above background
  editors/viewers. File/panel menu operations use the current manager pane.
- Main/context Help is switchable outside blocking forms; Help inside a decision
  remains modal. Context Help retires with its document. Destination trees,
  settings, confirmations and Tetris pages retain blocking semantics. Tetris
  now exposes the main menu; archive metadata moved from F9 to Alt+I.
- Modeless native Dialog/Group composition preserves native widgets, shadows
  and focus. Popup painting follows each native page shell after move/resize.
  Tool bounds initialize from declarations; resizable tools maximize within the
  desktop, preserving the main menu. Cursor composition remains owner-local.
- Updated only the 80 appearance captures for Calculator, standalone Help,
  command/file histories and bookmarks; all other 240 captures stay unchanged.
  Added ownership, overlapping activation, cycling, source-panel navigation,
  retained utility state, background completion, clipping/immutable rendering,
  blocking-decision and live-terminal workflows. Windows/Linux remain skipped.
- Validation on macOS ARM64: all 71 native test executables passed (659 tests,
  one opt-in Trash test ignored), including 11 tool-window regressions and the
  real-terminal workflows. Formatting, all-target Clippy with warnings denied,
  release build, no-default-features check and doc tests passed. All 11 release
  terminal tests passed, including menu access from Tree, Calculator switching,
  overlapping documents, resizing, shell handoff and terminal restoration.

### Visible button presses

- Shared push buttons now follow DN DIALOGS.PAS DrawState: the face shifts one
  column right, arrows disappear and the shadow clears while held. Mouse release
  inside activates; dragging outside restores the face and releasing cancels.
  Fast clicks and Enter/Space retain a short non-blocking press indication.
- Terminal input decorates existing controller dispatch, retaining modal/document
  ownership, layout revisions, disabled controls and file-operation safeguards.
  Resize, owner replacement and Esc retire pending presses; paste cannot leak
  through a held button. Prepared frames capture the feedback for immutable paint.
- Native FileDialog skinning now respects Button::is_down instead of repainting
  every face as raised. Its existing native mouse capture remains authoritative.
- Added shared/native/plugin/Tetris, translated geometry, custom palette, Unicode
  symbol, cancellation and stale-target tests plus a real-terminal hold/drag/
  release workflow. Unpressed appearance fixtures remain unchanged.
- macOS validation: 647 tests passed across 70 executables; one existing opt-in
  Trash test ignored. Formatting, all-target Clippy, release, no-default-features,
  doc tests and all ten release PTY checks pass. Windows/Linux skipped.

### Per-plugin defaults and explicit enable overrides

- MP3 Player is now disabled by default and absent from Utilities until enabled
  in Options → Configuration → Plugins. Calculator and Tetris keep their enabled
  defaults. Built-in defaults are centralized in `plugins::enabled_by_default`.
- Config keeps user overrides separate: existing `[plugins].disabled` remains
  supported, and optional `enabled` records explicit opt-ins so default-off tools
  remain enabled after saving/reloading. Old configurations without overrides use
  compiled-in defaults. Unknown IDs are preserved; malformed or contradictory
  override lists are rejected without replacing the saved file. TOML stays v2.
- Added default/legacy-config, enable/disable persistence, unknown-ID and invalid
  publication tests, plus settings Cancel/Apply and hidden-menu/blocked-launch
  coverage. The real-terminal player workflow explicitly enables the prototype.
  Only the 16 Plugins checkbox appearance captures changed.
- macOS validation: 639 tests passed across 69 executables; one existing opt-in
  Trash test ignored. Formatting, all-target Clippy, release, no-default-features,
  doc tests and all six release terminal walkthroughs pass. Windows/Linux skipped.


### MP3 Player UI prototype

- Added a third built-in plugin, MP3 Player, to Utilities and the existing Plugins
  configuration list. It is disabled by default, opens as a singleton document and
  is hidden/retired through the same enablement and owner guards as other tools.
- Adapted CDPLAYER.PAS's three-row counter and transport arrangement into compact
  36×9 and expanded 36×16 layouts, preserving space for native shadows/borders.
  Track/time remain at zero; the MP3 indicator replaces CD-specific mode letters.
  Existing configured palettes and English/Russian captions are used. Controls
  are UI-only: no file picker, file reads, audio, metadata, player timers or
  dependencies. Expanded mode visibly identifies the prototype; F1 explains it.
- Added an optional internal plugin zoom-action hook and a shared window zoom
  dispatcher. Title controls/double-click, Alt+Z, menu and window-list Zoom toggle
  this player's view; other windows retain native maximize/restore. Plugin shells
  take their initial placement from the first declared window geometry rather
  than Tetris-sized assumptions, without replacing native view identities.
- Tested singleton/reopen reset, focus traversal and hidden-focus collapse,
  inert controls/paste, help, disabling with owned Help open, stale targets,
  fixed-size arrangement beside editors/Tetris, movement feedback, resize,
  localized/custom palette frames, clipping and immutable repeated painting.
  Only the 16 Plugins settings appearance captures changed; 304 others match.
- macOS validation: 637 tests passed across 69 executables, with one existing
  opt-in Trash test ignored. Formatting, all-target Clippy with warnings denied,
  release build, no-default-features and doc checks pass. All six optimized
  real-terminal walkthroughs (plus three PTY decoder regressions) pass, including
  the new player workflow. Windows/Linux validation remains skipped.
- Original CDPLAYER.PAS copyright and license attribution are reproduced in
  THIRD_PARTY_NOTICES.md; no original CD/hardware implementation was ported.


### Temporary drag highlighting

- Following VIEWS.PAS TFrame's sfDragging palette, the captured window's frame
  and title turn white on green while dragging, resizing or using Size/Move.
  Contents remain unchanged. Release, acceptance, cancellation, terminal resize
  and owner retirement restore normal colors, including custom frame palettes.
- Capture identity is recorded in LayoutSnapshot. Immutable scene composition
  applies the temporary perimeter colors before shared translation/clipping;
  no saved palette slots or native control state are modified by painting.
- Focused macOS validation: 43 regression tests across six executables passed,
  including native transport, existing appearance captures, floating windows,
  arrangement and all five real-terminal walkthroughs. Formatting, all-target
  Clippy with warnings denied, release build, no-default-features, doc tests and
  the five optimized-release walkthroughs pass. Windows/Linux remain skipped.


### Tile and Cascade

- Manager menu and the shared Alt+0 window list expose Tile and Cascade for
  documents, including fixed-size Tetris. File panels and modal windows retain
  their placement. No new shortcuts or saved workspace format are introduced.
- Tile follows DN's divider/remainder layout, with minimum-aware partitioning
  and alternative column counts. A fixed-window strip fallback fits mixed
  editor/viewer/Tetris layouts that balanced columns alone would reject.
  Creation order keeps repeated tiling stable.
  Cascade follows DNAPP.PAS's diagonal offsets and common bottom/right edge in
  native stacking order. Both preserve activation, MRU and z-order.
- A pure planner validates all rectangles before the native host commits the
  complete layout. Failure changes no document bounds or restore preferences.
  Success uses existing clipping, stale-frame validation and immutable painting;
  arranged floating rectangles become Alt+Z restore geometry. Terminal resizing
  clamps without automatically retiling or forgetting preferred rectangles.
- Tests cover mixed documents, translated minimum sizes, Unicode/cursors, repeated
  painting, independent undo, focus, restore/resize, atomic fit failure, blocking
  dialogs/manipulation, fixed game dimensions and placement, disabled controls and window-list
  mouse/keyboard agreement. A real-PTY walkthrough arranges overlapping editor
  and viewer windows and verifies untouched files and terminal restoration.
- Only the 16 window-list appearance captures changed to accommodate the two
  additional controls; the other 304 shared appearance captures are unchanged.
- Corrected the initial exclusion of Tetris: its Tile/Cascade actions now work
  even when it is the only document. The game keeps its 54×23 board and Cascade
  clamps its offsets at 80×25 instead of clipping/rejecting a full-height game.
  Added rendered-border, polling, actual Alt+0/mouse, editor typing/undo and
  real-terminal mixed-game regressions rather than only geometry assertions.
- macOS validation: 623 tests passed across 67 native executables, with one
  existing opt-in Trash test ignored. Formatting, all-target Clippy with warnings
  denied, release build, no-default-features, doc tests and all five optimized
  real-PTY walkthroughs pass. Windows/Linux validation remains skipped.


### DN-style color editor

- Replaced the Classic/Terminal picker with native group/item lists, 4×4
  foreground/background selectors, sample text, DN defaults and Color/B/W/Mono
  presets, following original COLORSEL.PAS and DN.DNR. VGA and blink omitted.
- A shared component/attribute slot catalog resolves custom colors through native
  controls, composed dialogs, menus, manager panes, editor/viewer text, Help,
  clock and function bars. Shared attributes within a component are labeled as
  shared; raw game colors and physical swatches retain their indices.
- Live preview, full Cancel/title-close rollback and existing guarded settings
  saving remain. Accepted colors persist as validated integers in `[colors]`;
  legacy terminal-palette configuration normalizes to DN defaults.
- Added native selector, keyboard/mouse, movement/stale-hit, scoped rendering,
  Unicode transport, preset and temporary-file configuration regression tests.
  Only the 16 Colors appearance fixtures changed; the remaining 304 captures
  are unchanged. Colors captures isolate their dialog from variable manager
  paths/free-space data, with native shadows also tested directly.
- macOS validation: 608 tests passed across 66 native executables, zero failures,
  one existing opt-in Trash test ignored. Formatting, all-target Clippy with
  warnings denied, release build, no-default-features check, doc tests and all
  three optimized-release PTY walkthroughs pass. Windows/Linux remain skipped.


### Controller extraction and regression stabilization

- Copy/Move draft option changes and child requests, editor Find/Replace input,
  viewer search drafts and group-selection input use narrow state controllers.
  Copy/Move keyboard and mouse actions share one host bridge. Existing hosts
  retain validation, modal lifecycle, shared defaults and filesystem safeguards.
- Added lifecycle sequences for real background loads, focus/resize, repeated
  opens, guarded closes, nested Help and independent undo. Channel-gated running
  workers verify stale generation/owner rejection and current background replies.
- Added macOS PTY walkthroughs for floating windows, FileDialog/Help,
  Tetris pages, settings cancellation, Unicode mkdir, movement/paste isolation,
  resize, output handoff and terminal restoration. The Rust harness needs no
  interpreter or new dependency and touches only temporary fixtures.
- macOS validation: 595 tests passed across 64 native test executables, zero
  failures and one existing opt-in Trash test ignored; all 320 frozen appearance
  captures unchanged. Formatting, all-target Clippy with warnings denied,
  release build, no-default-features check and doc tests pass. Both checked-in
  PTY walkthroughs also pass against the optimized release binary.
  Windows/Linux validation remains skipped.

### Ownership and controller boundaries

- Guarded document closes use one App retirement coordinator. Desktop removals
  emit the same lifecycle notification for internal alias coalescing. Reconciliation
  drops owned modals/requests, plugin bindings, native modal/page geometry, capture
  and obsolete published hits. A running editor save prevents document removal.
- Input eligibility shares live-owner, foreground, modal and frame-revision checks.
  Modal proposals now carry their layout revision as document proposals already
  did. Output mode, screensavers and manipulation block interactive delivery.
- Settings and common prompt controllers accept draft state and explicit inputs,
  returning typed effects. Only their host bridges commit configuration, submit
  file operations, present Help or change modal lifetime. Existing appearance,
  focus order, Unicode input, safe defaults and submission guards remain.
- macOS validation: 584 tests passed, one existing opt-in test ignored; appearance
  fixtures unchanged. Formatting, all-target Clippy, release/no-default-features
  checks and release PTYs for floating windows, settings drafts, Unicode prompts,
  cancellation, submission and terminal restoration pass. Windows/Linux skipped.

### Stabilization: presentation, task pressure and App workflows

- A shared internal placement adapter handles cells, cursor, hit regions and
  pointer coordinates for root frames, floating documents, plugins and composed
  dialogs. Existing native FileDialog/Help adapters and appearance are preserved.
- The four-worker/sixteen-slot task pool prunes obsolete queued requests and
  retains saturated work with its owning Task for nonblocking admission retries.
  Cancellation, generations, draft/save guards and dedicated file jobs remain.
- App's document, modal, polling, quit and configuration coordination lives in
  focused modules. Polling order and public entry points remain unchanged.
- Validation on macOS: 577 tests passed, one existing opt-in test ignored; all
  320 frozen appearance captures unchanged. Formatting, all-target Clippy,
  release/no-default-features checks and release PTY walkthrough pass.
  Windows/Linux validation remains skipped.

### Floating desktop (macOS)

- Native Window shells retain geometry for editor/viewer documents, the game,
  owned modals and plugin pages. The manager remains the fixed background.
- Title dragging, corner resizing, maximize/restore and Ctrl+F5 Size/Move use
  native geometry with typed, generation-checked surface targets. Manager focus
  does not raise its background above floating documents. Close/save guards stay
  in the existing controllers.
- Each visible document prepares its own viewport. Immutable scene composition
  publishes clipping, revision, cursor and hit metadata for each surface. Native
  transport encodes the combined frame within one glyph-token lifetime.
- Help and FileDialog use placement adapters; nested children have their own
  placement. Tetris pages may extend beyond the game and pause gravity during
  manipulation. Preferred floating rectangles survive terminal shrinking.
- Geometry is session-only. Movable panes, tiling, cascading and persistence are
  excluded. Windows/Linux validation is still skipped.
- macOS validation: complete native suite (569 passed, one existing ignored),
  doc tests, formatting, all-target Clippy with warnings denied, release build and
  no-default-features check. Live release PTY checks cover overlapping documents,
  mouse restore-and-drag, FileDialog/Help movement, game pages, paste isolation,
  resize, output handoff and terminal restoration.


### Architecture
- Native Rust `dn`: Turbo Vision/Crossterm/Chrono, Unicode segmentation, Unix libc;
  owned presentation geometry/styles/text and native headless test captures;
  macOS native Trash via `trash`, Windows native shell APIs; minimal ZIP/TAR/gzip
  codec features via zip/tar/flate2; TOML parser for grouped preferences.
- Session Desktop owns editor/viewer content, plugin window references, the built-in
  tool registry and stable WindowId values;
  default Turbo Vision build reads selection from the native Desktop/Window
  registry. Multiple editors/viewers use ID-targeted access and session geometry; the
  permanent manager remains the base. Owned modal IDs gate native dispatch.
  Request scopes reject retired owners and replaced generations. Viewport
  preparation produces immutable layout snapshots; painting is read-only.
- Modular app/input/panels, operations, dialogs, configuration, editor, viewer
  and utilities. Shared focus policy and explicit viewport preparation.
- Cancellable panel scanners; bounded short-task pool; dedicated file-operation
  and traversal workers. Native filesystem boundary and owned sibling staging.
- Shared iterative traversal sends bounded Find/size updates. Dedicated discovery
  state owns session dialogs/options/results; quick view owns debounced reads.

### Implemented

- Compact dialog buttons reserve both DN focus arrows using translated Unicode
  caption widths. Import/common prompts, Copy/Move, archive and game rows share
  sizing with their mouse bounds; native captions, actions and safe defaults stay
  unchanged. Regression coverage checks Tab/BackTab, cancellation and both markers
  across English/Russian, both palettes and two terminal sizes. Private release
  PTYs verify Import/Copy/Move cancellation, unchanged files and terminal recovery.
  macOS ARM64: 542 tests pass, one opt-in native Trash test ignored; formatting,
  all-target Clippy, release and no-default-features checks pass. Windows/Linux
  validation remains deferred.

- Further shared mechanics: seven list controllers use explicit viewport policies;
  double-click helpers preserve row/WindowId/path identity and distinct timeout
  boundaries. MRU histories share insertion with existing 16/100 limits. Profile/
  regional choices use explicit typed variants instead of probing Config copies.
  Five one-shot task consumers share slot retirement while retaining generation
  checks, errors and cancellation. Ten dialog scopes register key/mouse/spec/focus
  hooks in one adapter table. Six more UI suites share private fixtures/input/
  render helpers. All 320 macOS pre-refactor frame/cursor/hit captures match.
  Native suite: 538 pass, one opt-in native Trash ignored. Formatting, all-target
  Clippy, release/no-default checks and temporary-fixture PTYs pass. Windows/Linux
  validation remains deferred. See docs/SHARED_UI.md.

- Shared UI logic: command bindings/shortcut presentation/help reside in commands;
  semantic dialog colors, centering and standard button metrics use dialog_theme.
  Boolean settings and TOML v2 serialization share typed field descriptions; form
  metadata supplies titles, dimensions and existing field layout. Proposal::deliver
  gates focus/action delivery by live ownership, with a shared controller focus
  adapter for prompts/settings/editor/viewer/tools and plugin Focus events. UI
  test suites share private fixtures and input/render helpers. All 192 frozen
  pre-refactor cell/style/cursor/hit captures match across languages/palettes/
  shortcut profiles and two sizes. Existing appearance, key precedence, draft
  semantics and filesystem safeguards remain. See docs/SHARED_UI.md.

- Editor menus and editor/viewer command bars share `src/menu/definition.rs` with
  the manager: editor category order/enabled state, captions, actions, separators,
  explicit status keys and widths are declared there. Editor File opens by named
  identity; traversal derives enabled categories from the definition. Paragraph,
  blank function-key slots, viewer text/Hex guards and existing bindings remain.
  Reversing editor categories and both bars passes the identity/mouse/keyboard
  regressions; the shipped order remains unchanged.

- Main menu hierarchy is declared in `src/menu/definition.rs`: root order/labels,
  entries, separators, submenus and built-in plugin placement/shortcut captions.
  Native painting and navigation consume the same definition; `RootId` preserves
  F9, sort shortcuts and registered plugin categories when roots move. Built-in
  plugin metadata derives from the hierarchy. Reversing root order passes the
  category-identity shortcut regressions; the shipped order remains unchanged.

- Options → Configuration → Plugins lists registered modules using native shared
  checkboxes and OK/Cancel draft semantics. Disabled tools stay in the settings
  list but disappear from launch menus; shortcuts cannot launch them. Enabling
  restores their menu entries. Applying a disable retires live tool
  windows and owned modals while retaining calculator history and pending Tetris
  scores. Existing TOML v2 stores optional `plugins.disabled` IDs using normal
  desktop/save-on-exit behavior; old configurations enable all tools and unknown
  IDs survive saving. Registry extension, long-list scrolling/stale clicks,
  configuration safeguards, localization and lifecycle tests are included.
  macOS ARM64: 538 tests pass (one opt-in native Trash test ignored); formatting,
  all-target Clippy, release and no-default-features checks pass. Release PTY
  verifies cancellation, disable/re-enable, blocked shortcuts, live game closure,
  explicit saving, resize and terminal restoration. Windows/Linux skipped.

- Built-in Plugin API: Calculator and Tetris implement one internal `ToolPlugin`
  interface with registry metadata, owner-bound events, native controls/views,
  injected activity/time and Close/Copy/Help effects. Controllers have no `App`
  access. Calculator state and Tetris game/score state belong to their modules;
  Desktop content holds a plugin ID. Tetris participates in window switching and
  pauses while inactive, blocked or too small. Existing score format/import/write
  safeguards and calculator session history remain. No external loader, SDK,
  dependency or config change; other utilities/editor/viewer are unchanged.
  macOS ARM64: 515 tests pass (one opt-in native Trash test ignored), formatting,
  all-target Clippy, release and no-default-features checks pass. All 128 pre/post
  cell/style captures match. Release PTYs cover independent module state, Tetris
  window switching/inactive gravity, native controls, owned Help/paste isolation,
  score-name cancellation, resize and terminal restoration. Windows/Linux skipped.
  See docs/BUILTIN_PLUGINS.md for the contract and registration procedure.
- Game-only DN 1.51 fidelity: Classic/Pentix share all 27 original figure
  descriptions, rotations, wrapped colors and delayed-lock Down/Space behavior.
  Setup adds mode selection and uses the current level; native pages share
  geometry and preserve nested Help drafts/focus. Qualifying results follow
  Game over → Name → mode-specific Top Ten; cancellation never submits a score.
  Safe v3 tetris.conf reads v1/v2, retains separate bounded leaderboards and game
  preferences, and imports both dn.tet halves without modifying the source.
  Original-game license/attribution accompanies the port. Full macOS suite and
  final game/native-renderer regressions, fmt, all-target Clippy, release and
  no-default-features checks pass. English/Russian fixture-only release PTYs
  cover both modes, nested Help, Cancel/Skip, independent scores, resizing and
  terminal restoration. Windows/Linux validation remains deferred.

- Remaining shared controls: advanced Copy/Move, destination history, archive and
  discovery tools, compare/export/file histories, navigation, window/command lists,
  calculator/history, character chart, information tools, colors/screensaver,
  import preview, pattern/columns/file info, messages and progress derive native
  widgets, traversal and mouse bindings from `DialogSpec`. Tetris pages use
  document-owned definitions while retaining the custom board/rules. Controllers
  retain drafts, validation, asynchronous work, source-removal and no-overwrite
  safeguards. Disabled focus cannot submit an unrelated default; changed action
  availability retires stale mouse frames without invalidating stable radio hits.
  Tetris uses the native DN status footer and export choices use native radios.
  macOS ARM64: 512 tests pass (one opt-in native Trash test ignored), formatting,
  all-target Clippy, release and no-default-features checks pass. 128 pre/post
  dialog captures match except the native export radio marker. Isolated release
  terminal checks cover Copy/Move, tools, histories, Tetris, resize and restoration.
  Windows/Linux validation remains skipped.

- Document-dialog shared controls: editor search/replace, replacement confirmations,
  unsaved guards, Go To/tab-width prompts and legacy editor help, plus viewer search,
  derive painting, traversal and semantic hits from `DialogSpec`. Search flags,
  Unicode field editing, undo, replacement sessions and save/close safeguards stay
  document-owned. Invalid guard focus falls back to Cancel; native file pickers
  remain on their existing path. The remaining forms are consolidated above.

- Shared-control pilot: generic prompts and configuration settings derive native
  painting, traversal, default/cancel proposals and mouse bounds from one internal
  `DialogSpec`. Actual field/checkbox/choice/button types replace the pilot's
  duplicate traversal construction; existing controllers retain values, Unicode
  editing/limits, validation, drafts and file-operation safeguards. Modal/owner
  receipts reject stale proposals. Keyboard/regional choice children stay owned;
  advanced Copy/Move, tool dialogs and Tetris now share the structure as well.

- F2 user-menu native painting keeps the application menu palette when embedded
  in a dialog, so rows use grey/red DN colours and full-width green selection.
  Paired mnemonic markers are adapted for MenuBox without highlighting the next
  letter; the selected mnemonic stays red. The localized hint fits the minimum
  supported width. Source switching, definition editing and command review remain.

- Dialog traversal normalizes both Shift+Tab encodings, wraps through enabled
  controls and recovers stale selection to a valid endpoint. Pattern/editor
  prompts, dirty-close and replace guards, histories and Tetris pages own explicit
  focus. Enter follows the highlighted button/default; Esc cancels. Tetris name
  cancellation retains the draft without an anonymous write; Skip name remains
  explicit. Main game buttons are tabbable and suspend gravity until board focus
  returns. Discovery/archive/character-table traversal skips unavailable actions;
  radio/checkbox choices use Space, with Enter invoking the displayed default.

- Default button appearance is independent of keyboard focus. Game-over Continue,
  score-name OK, game Help, editor prompts/search and safe unsaved Cancel, settings,
  histories, window lists, tree/archive actions, filters and tool dialogs show
  their existing Enter action immediately. Focused alternative buttons suppress
  the implicit highlight; unavailable actions are not promoted. Native input/list
  focus and existing command/confirmation controllers are preserved.
  macOS ARM64: 494 tests pass (one opt-in native Trash test ignored), formatting,
  all-target Clippy, release build and no-default-features checks pass. Native
  terminal checks confirm the first-paint game-over/name/settings highlights and
  terminal restoration. Windows/Linux validation remains skipped.

- Terminal output reveal uses the real primary terminal/scrollback, without a
  shell or transcript replay. Classic Ctrl+O toggles; Mac Ctrl+O twice preserves
  existing prefix commands; Alt+F5 and Manager menu also reveal it. Output input
  is read-only with atomic paste, no mouse capture, deferred painting and live
  background polling. Ctrl+O/Esc/Enter returns with full redraw and unchanged
  command draft/pane state; post-command return accepts these keys too.
  macOS ARM64: 482 tests pass (one opt-in native Trash test ignored), including
  PTY checks for both shortcut profiles, untouched output while hidden, paste
  consumption, resize, command return and terminal restoration. Formatting,
  all-target Clippy, release and no-default-features checks pass. Windows/Linux
  validation remains skipped.

- Native Rename/move now shares DN's 59×16 Copy composition, destination history,
  Tree and Help, with operation-specific captions/results. Source removal is
  checked and locked; refusal remains the default and Skip preserves existing
  destinations and skipped sources. F6/Shift+F6 keep their existing base paths.
  Native exclusive rename stays fast; optional space checking applies only to
  copy fallback, while write verification forces staged copy then guarded cleanup.
  Temporary-fixture tests cover native identity, verification/cancellation/races,
  batch cleanup, skipped directories/links, modal ownership and immutable layouts.
  macOS ARM64: 476 tests pass (one opt-in native Trash test ignored), formatting,
  all-target Clippy, release build and no-default-features checks pass. An isolated
  terminal run covers F6/Shift+F6, native/verified moves, refusal/skip, history,
  Help/Tree, resizing and terminal restoration. Windows/Linux validation skipped.

- Expanded native Copy dialog follows original DN's 59×16 resource layout:
  refuse/skip collision policy, optional space preflight and staged read-back
  verification, verified copy then guarded source removal, destination history
  and an owned directory-tree picker. Overwrite/append/refresh/descriptions remain
  disabled. Default no-replace behavior is preserved; Skip never merges folders
  or removes skipped sources. History retains native paths; child receipts name
  the originating modal. Temporary-fixture tests cover races, corruption,
  cancellation, insufficient/unavailable space, symlinks, focus and ownership.
  macOS ARM64: 466 Rust tests pass (one opt-in native Trash test ignored), fmt,
  all-target Clippy, release and no-default-features checks pass. Isolated native
  terminal Copy/Help/Tree/history/skip/verified-removal and restoration pass.
  Windows/Linux validation remains skipped.
Current Turbo Vision status is authoritative in docs/TURBO_VISION_MIGRATION.md;
older increment entries below also record earlier migration stages.

- Shared dialog/control replacement: actual Turbo Vision Dialog, Button,
  InputLine, CheckBox/RadioButton, ComboBox, ListBox, Memo, GroupBox, ScrollBar,
  ProgressBar, MenuBar/MenuBox and StatusLine replace shared hand-drawn controls.
  Directory trees use OutlineViewer backed by existing asynchronous scans.
  Messages, confirmations, operation prompts, settings, search/numeric dialogs,
  histories/bookmarks/windows, discovery/archive lists, utilities and game pages
  share the adapter. Owned settings choice children retain draft/Cancel semantics;
  existing filesystem, save/quit and stale-result safeguards remain in controllers.
  Modal controls are children of one native Dialog/Group, with owner-relative
  bounds and full native button/window shadows. The published group validates
  button proposals; existing controllers still authorize actions. Unicode cell
  encoding and existing byte limits remain.
- File columns use native ListBox/ListViewer controls with DN-specific metadata,
  column-major ordering, marks and colours; native ScrollBar draws tracks/thumbs
  and handles arrow/page steps. Wide-integer thumb dragging retains endpoint safety.
  Quick view, text viewing and information previews use bounded native TextViewer
  controls; existing wrapping, search highlighting and asynchronous ownership remain.
- Context help uses native HelpWindow/HelpViewer with Contents, cross-references,
  scrolling and Alt+F1 history. Help stays inside its owned modal and restores its
  parent. Welcome reuses this Help window with action links and its existing
  first-run/menu rules. Both share DN's centered 72×20 geometry and contextual
  native status line. DOS HELPFILE/FLPANEL/FVIEWER and dialog resources guide behavior.
  See docs/TURBO_VISION_MIGRATION.md for current validation.
  Terminal workflows cover native controls, Unicode, cancellation, safe destinations,
  multiple documents, resize, shell handoff and restoration. Windows/Linux execution
  remains excluded. See docs/TURBO_VISION_MIGRATION.md for scope and boundaries.
- Editor Open/Save As now use Turbo Vision's actual FileDialog and its native
  input/list/buttons, directory browsing, wildcard filtering and hidden-file
  control. The existing event loop and owned modal stack drive the widget;
  preparation captures an immutable scene. Document reuse, safe background I/O,
  destination reservations and quit cancellation remain guarded by DN. Unicode
  filename typing/paste, translated controls, mouse release routing, nested help
  and failure recovery have regression coverage. Native directory enumeration
  remains synchronous upstream; picker names use UTF-8. macOS ARM64: 434 tests
  pass (one existing opt-in Trash check ignored), formatting, all-target Clippy,
  release/no-default-features checks and a native file-dialog terminal workflow.
- ASCII/CP437 character grid now uses Turbo Vision's reusable Table for drawing,
  keyboard navigation and mouse selection, retaining DN styling, byte details
  and internal clipboard behavior. The showcase's ASCII table is not exported.
  Tests cover every byte, both palettes, page ownership, immutable rendering and
  clipping; a native terminal check covers copying a CP437 glyph into the editor,
  retained selection, resizing and terminal restoration.
- Multi-document foundations: distinct non-reusable WindowId values, resolved-path
  reuse and pending-open coalescing, per-document buffers/history/search/scroll,
  Save As destination reservations, targeted close and MRU quit review. Discarded
  buffers survive cancellation/settings failure. Modal entries own their payloads,
  parent and return focus; native receipts carry modal/owner identity. Shared
  request scopes gate all worker results. Immutable render results carry the
  scene, cursor and translated/clipped hit regions; stale frames are rejected.
  macOS ARM64: 423 tests pass (one existing opt-in native Trash check ignored),
  formatting, all-target Clippy, release and no-default-features checks pass.
  Native terminal checks cover three editors/two viewers, independent undo,
  discard/quit cancellation, Save As, resize, shell handoff and restoration.
  See docs/DOCUMENT_FOUNDATIONS.md for invariants and validation.
- Turbo Vision is now the sole renderer and a mandatory dependency. The previous
  toolkit's text/style/layout aliases, legacy renderer/transport, feature gates and
  duplicate pane/Tetris painters are removed. `--no-default-features` still builds
  the native UI.
- Owned presentation types handle bounded layout allocation, styles and full
  Unicode text. The native codec has one glyph-reference plane and no retained
  legacy pixels. Existing behavioral tests use a native headless snapshot sink;
  frozen geometry/wrapping and a 40-scene before/after capture preserve appearance.
  Independent ANSI decoding checks 1,876 native frames and mouse/cursor behavior.
  Native Desktop/modal input/focus and existing editing/filesystem guards remain.
  Local ARM64: 405 tests pass (one opt-in native Trash check ignored),
  fmt/Clippy/release/no-default-features builds and interactive pane/game/viewer/
  quick-view/calculator/editor/Save As/resize/shell-restoration checks pass.
  Windows/Linux validation stays excluded; Intel Mac execution is also unvalidated.
- Native main file-manager drawing: both panes (brief/details and all columns),
  headers, rows/type/tag/selection colors, scrollbars, filters/quick search,
  details/totals/space, menu bar/clock, command line/cursor and function bar now
  use a shared native scene. Existing workers, commands and mouse targets remain.
  Menus/dialogs/quick view now share native drawing with the panes; the later
  shared-painter increment preserves inherited colors and menu shadows directly. Footer presentation is toolkit-
  neutral. Persistent native pane controls handle Tab focus and focused navigation,
  paging, marking and guarded open/parent commands. Command-line/shortcut/modal
  precedence remains. Mouse dispatch and other control ownership still need work.
- Native Tetris page drawing: Setup, Help, Top Ten, Game Over and name entry now
  join the play window on the native drawing path. Focused controls, score-save
  errors/retry buttons, Unicode field scrolling and cursor position are preserved.
  Existing game input/controllers and mouse dispatch remain. Native-vs-original
  comparisons cover 420 frame pairs across palettes, languages and sizes.
- Native Tetris play-window drawing: the default runtime paints the game frame,
  well/pieces, Info/Next/Best panels, pause banner, buttons and footer directly
  through Turbo Vision. Existing rules, keyboard/mouse actions and score storage
  remain. The subsequent native page increment also replaces the game pages.
  Native glyph references are independent of the retained canvas; differential
  comparisons cover text/colors/targets, both palettes/languages, transitions and
  resizing. This is the first game renderer slice, not a full game control port.
- Native Turbo Vision desktop/control increment: stable document identities map
  to native views; TV owns selection/z-order, with no second active-screen cache.
  Full-screen native documents paint the retained skin and a native foreground
  modal scope gates input. Native close cannot bypass application save/exit
  guards. Welcome and path/operation prompts use native Dialog/Group focus and
  Button commands plus a Unicode custom field. Existing mouse targets and
  legacy visual composition remain; other controls/menus still require porting.
  Full migration is NOT complete. No workflow runs, UI redesign, configuration
  changes or filesystem-policy changes belong to this increment.
  macOS ARM64: fmt, all-target Clippy, 391 passing Rust tests (one existing
  opt-in native Trash test ignored), release build and 36 decoded visual scene
  comparisons pass. Original-backend desktop/welcome/dialog/terminal/workflow
  checks: 36 pass. Native PTYs pass Welcome/settings/help return, Unicode mkdir
  cancel/submit, resize, editor/window/unsaved guards, calculator, Tetris and
  shell handoff/restoration. Windows-target Clippy is blocked by Cargo's
  windows-numerics path-source/cache error; native Intel/Windows/Linux untested.
- Turbo Vision migration IN PROGRESS on feature/turbo-vision: pinned 4.1.0 core,
  real TV custom View/diff buffer and event transport enabled by default. The
  existing legacy canvas/control/focus layers remain; this is NOT a full native
  widget/window migration. See docs/TURBO_VISION_MIGRATION.md for required work.
  Transport preserves indexed palette semantics, complete graphemes, wide-cell
  continuations and cursor order. One Session keeps paste and exit/suspend guards.
  Original backend builds with --no-default-features. Dependency notice included
  in release archives; no workflow triggers or external runs changed.
  Transport: 36 independently decoded screen/palette/size comparisons pass;
  glyph/color/cursor/resize and bounded-token tests pass. Mac ARM64 native PTY
  editor/window-list, calculator, Tetris and shell suspend/resume workflows pass.
  Fallback terminal/welcome/workflow checks (19) and packaging helpers (11) pass.
  Native Intel/Windows/Linux are not validated.
  Final transport increment: fmt/all-target Clippy/386 Rust tests/release pass
  on macOS ARM64 (one existing opt-in native Trash test ignored). Full native
  remaining control/renderer migration is outstanding; do not call it complete.
- Tetris presentation follows the DN game/setup/Top Ten references: framed
  Info/Next/Best sidebar, New/Setup/Top 10/Pause shadowed buttons and title close;
  Name/Start/End/Score dotted leaders, centered OK and conditional Retry save;
  ten original named level choices and preview checkbox with keyboard/mouse
  focus, OK/Cancel and title cancellation. Classic Tetris only; no Pentix
  placeholder. English/Russian resources. Board mechanics, scoring, high-score
  persistence/import and name entry safeguards remain unchanged.
  macOS ARM64 fmt/all-target Clippy/381 tests/release pass (one existing opt-in
  native Trash test ignored). Both palettes/languages, resizing, full u64 score
  columns, setup cancellation/apply and mouse targets covered. Native PTY workflow
  checks game/setup/Top 10, level/preview apply, title cancel/close, shell input
  and terminal restoration. Native Intel/Windows/Linux remain untested locally.
- Calculator-only compact 72×18 DN layout: framed black expression field with
  session-history dropdown, radio choices beside a framed right-aligned result
  box, and shadowed Evaluate/Copy/Close/Help buttons. Adds EXP scientific copy
  (15 significant digits) while preserving exact DEC/HEX/BIN/OCT evaluation.
  History recall does not execute/evaluate, help retains expression state, and
  truncated display values copy in full to the existing internal clipboard.
  English/Russian resources; other utility layouts and filesystem behavior unchanged.
  macOS ARM64: fmt, all-target Clippy, 379 tests passed (one existing opt-in
  native Trash test ignored), release build; calculator PTY workflow covers
  evaluation/EXP, copy, history recall, help/return, exit and terminal restoration.
  Both palettes/languages, 80×25/larger/resized screens, clipboard preservation
  and long-value copying covered. Other platforms not run locally.
- Classic DN panel scrollbars use a white strip with black stippling, square
  position marker and arrow buttons on both active/inactive panels. Disabled
  controls remain subdued; Terminal colors and scroll geometry/input are unchanged.
  Verified both layouts/panels/profiles at 80×25 and 132×40, including resize,
  arrows, wheel and drag. macOS ARM64 fmt/Clippy/full tests/release pass.
- Session window list (Manager → Windows…, editor File → Windows…, Alt+0;
  Mac-friendly Ctrl+O then U) switches between the permanent file manager and
  one retained editor/viewer. Stable identities reject stale mouse targets;
  closing active content returns to the most recently used remaining screen.
  F4 resumes retained editor; Open/exit retain unsaved guards, including hidden
  editors. Exit after editor approval still cancels/waits for operation/export
  workers. English/Russian dialog uses existing chrome and palettes, supports
  keyboard/mouse, resizing and modal precedence. No dependencies/config changes;
  multiple documents, cascade/tile and games in the list remain deferred.
  Verified on macOS ARM64: fmt, all-target Clippy, 376 tests passed (one existing
  opt-in native Trash test ignored), release build, and the 40-scene pre-Desktop
  UI baseline (cells/styles/mouse targets). Native PTY smoke checks window
  switching, retained drafts, hidden-editor exit/cancel/discard, successful status,
  shell input and terminal restoration with isolated settings. Intel/Windows/Linux
  execution remains unverified locally; no GitHub workflow was dispatched.
- Internal Desktop foundation replaces independent App editor/viewer/game fields.
  Lifecycle creation/removal maintains unique session IDs and the previous screen
  precedence; focus and rendering share its active identity. Editor/viewer modals
  and cancellable workers stay owned by their content; app-wide overlays unchanged.
  This foundation originally changed no UI; the session window list builds on it
  without adding further content ownership layers. Still one screen per kind.
- Windows settings use `%APPDATA%/Directory Navigator/config.conf`; no lookup,
  migration or writes in the former directory. Companion configuration files
  derive their location from the same settings path. macOS/Linux paths unchanged.
  Added isolated-process Windows regression for Unicode paths, first-run defaults,
  save/reload and untouched former settings. Mac fmt/Clippy/tests/release pass
  (364 tests, one opt-in ignored). Windows cross-check requires missing dependencies;
  download was declined, so native Windows validation awaits manual CI.
- Intel CI mouse-exit leakage reproduced on ARM64 with a 250 ms delayed release:
  the old 100 ms cleanup window returned the report to the shell. Shutdown now
  retains capture/raw input until release (one-second lost-release bound), then
  disables reports, flushes incomplete input and restores the terminal. UI unchanged.
  PTY regression covers fast/delayed/partial releases and keyboard exit; all
  restoration, clean shell input and process-status assertions remain enabled.
  All four Mac Cargo checks pass (364 tests, one opt-in ignored), plus 20
  consecutive ARM64 four-scenario PTY runs. Native Intel confirmation awaits
  manual workflow; no GitHub run was started and no CI checks/retries changed.
- config.conf uses typed TOML v2 sections only; no flat-format reader, conversion
  or migration backups. Invalid contents move to exclusive `_old_config.conf`
  (numbered on collision), then defaults load and normal saves work. Missing files
  use defaults; read-only/symlink/inaccessible/locked recovery failures remain errors.
  Native bookmarks and unknown TOML data survive saves; no .txt fallback.
  Existing lock/conflict/size/read-only/symlink/staging protections remain.
- Options → Import DOS settings reads bounded DN.CFG blocks in a cancellable worker,
  previews supported preferences/skips and offers Apply/Cancel with modal mouse/key
  controls. No source writes or automatic imports; paths/commands/desktop objects,
  palettes, Trash and confirmation policy are excluded. Mapping is independently
  implemented from documented source layouts; real DOS files remain untested.
- Manual Build unified draft release validates one SemVer, checks/builds native
  macOS ARM64/Intel, Windows x86_64 and Linux ARM64/x86_64 from an identical tree.
  All five must pass before the write-only final job tags sources and creates an
  unpublished draft. Downloads contain only five versioned binary archives;
  checksums stay internal. Branches stay unchanged; existing tags/releases refused.
  No signing, automatic dispatch or automatic publication. Separate Linux/Windows
  manual build workflows remain available without release permissions.
  Shared Python packager supports TAR.GZ and Windows ZIP; 11 helper tests,
  5 workflow-policy tests, YAML/shell checks and all four Mac Cargo checks pass.
  Local Windows cross-Clippy was blocked by Cargo's windows-implement cache error;
  native five-platform validation awaits manual dispatch. No GitHub run started.
- Windows-target all-target Clippy now passes with denied warnings on the Mac
  cross-check: narrowly documented Windows-only read-only staging cleanup lint
  exception; Unix-only test imports/mutability are correctly gated. Added a
  Windows regression test for abandoned read-only staging and untouched targets.
  Native Windows execution remains pending; no CI checks disabled or runs started.
- Live-handle ownership checks use Windows volume/file IDs through native API
  calls; path opens do not follow reparse points and failed queries reject ownership.
  Staging publish/cleanup, editor staging, config-lock cleanup and copied directory
  checks use this guard, avoiding creation-time collisions and replacement deletion.
  Regression tests retain moved/replaced stages and symlinks; a Windows-specific
  test forces identical creation times. Windows all-target Clippy cross-check
  passes; Mac fmt/Clippy, 343 tests and release build pass. Native Windows
  execution still requires the manual workflow.
- Workflow policy assertions normalize CRLF before locating the draft job;
  regression exercises LF/CRLF/mixed checkout endings without weakening rules.
  Policy regressions, Windows-target all-target Clippy and all four Mac Cargo
  checks pass (344 tests, one opt-in ignored); no CI run started.
- New-installation welcome uses Directory Navigator/Cargo version, profile-aware
  controls, deletion mode, Start/Keyboard settings/Help, and ≡ → Welcome reopening.
  Dedicated modal focus blocks background input/screensavers and survives resizing.
  Only successful initial loads without config.conf show it;
  dismissal uses normal settings persistence, with no onboarding key or dependency.
- Keyboard profiles Auto/Classic DN/Mac-friendly persist via config.conf/desktop.
  Classic DN is the default for new/missing/unknown settings on every platform;
  explicit Auto/Mac choices remain intact. Auto still follows the OS. Ctrl+O supplies
  function/letter/navigation alternatives with a context guide; text modals retain
  normal input, Esc/click cancels, menus/bars/help reflect the profile. Keyboard
  settings have draft Apply/Cancel and mouse controls; legacy aliases/guards remain.
- Global associations.conf beside config.conf: case-insensitive final extensions,
  extensionless names, internal viewer/hex/editor/default targets and explicit argv
  commands with native whole-argument %f/%d/%n expansion. Enter/double-click override
  archives; Ctrl+Enter/F3/F4 retain explicit behavior. Options Edit/Reload, automatic
  reload after editor close/startup/Load desktop, bounded background reads, inactive
  starter template, validation errors and stale-launch suppression. No new deps.
- Read-only dn.tet/DN.TET import decodes original 740/760-byte DOS tables, merges
  only Tetris top ten into tetris.conf without duplicate reimports, and preserves
  the source/Pentix data. CP437/CP866 selected on first import and remembered;
  unknown line counts display “—”. Modern Unicode scores and original scoring/
  qualification/tie rules remain; v1 score files read, v2 holds import metadata.
- Tetris final-score → qualifying Unicode name → highlighted top-ten flow.
  Named records include lines and start/end levels; Enter accepts, Esc records
  Anonymous. Immediate separate tetris.conf beside settings, independent of
  preference auto-save. Bounded UTF-8 validation, locked merging/atomic writes,
  malformed/read-only/link refusal and retryable session-retained failures.
- Classic three-row footer: cyan entry details, centered yellow selection with
  white figures, gray available/total volume space with white figures. Visible
  marks only; folders counted separately without recursion; unknown sizes marked.
  Width-aware exact bytes/binary units, English/Russian, shared list/mouse geometry.
  Native statvfs/GetDiskFreeSpaceExW snapshots in cancellable tasks; path-bound
  replies, five-second polling and explicit unavailable states. No new deps/keys.
- Alt+F8 / Utilities Commands History: session-only searchable list over the
  existing 100-entry MRU history. Unicode substring filter, navigation/mouse,
  Use recalls without execution; Cancel preserves prompt/cursor.
- File Copy names / paths: listing-order visible marks/highlighted entry to the
  internal clipboard, lossless conversion, CR/LF/2 MiB limits and atomic clipboard
  replacement. No dependencies/configuration keys added.
- English/Russian UTF-8 UI catalogs with English fallback; translated menu
  mnemonics retain English aliases. Configurable independent date order/separators,
  12/24-hour time/separator, preview and Apply/Cancel. Persisted in config.conf;
  legacy defaults unchanged. Clock reserves 13 cells in 12-hour mode. Panel,
  metadata and archive dates use regional formatting; machine timestamps and
  native paths/content stay unchanged. Some detailed diagnostics remain English.
- Release preparation: legacy Pascal files/resources moved intact to ignored
  original-dn/; Rust src/, tests/ and root Cargo commands remain unchanged.
  MIT license credits Dmitry Yarygin; original notices are confined to the local,
  ignored original-dn/ reference folder. README links to docs/USER_GUIDE.md.
  Build/binary/OS artifacts are ignored; Cargo excludes legacy/release artifacts.

- Dual Brief/Details panels, DN palette/borders/menus/clock/function bars, compact
  dialogs/title close controls, classic scrollbars, keyboard and mouse controls.
- Selection/wildcards, filters, sort modes, bookmarks, histories, file info,
  comparison and list export. Quiet periodic refresh, slash-free folder names,
  preservation of surviving marks/cursor and removed-folder recovery.
- Safe copy/move/mkdir/delete: exclusive destinations, native same-volume moves,
  staging, metadata preservation where supported, no recursive symlink following.
  Queued-entry/ancestor checks stop detected replacements; duplicate/overlapping
  batches are refused. Copy reads are bounded by initial size; Unix change times
  detect restored-mtime rewrites. Fallback moves preflight all copied items before
  source cleanup, recheck each removal and sync source parents. UI unchanged.
  Cancellation is rechecked immediately before entry changes/Trash submission.
  Confirmed Trash is the default; File Manager Setup changes deletion mode and
  Save/Load desktop persists it. Trash failure never causes permanent deletion.
- Enter/double-click browse supported regular archives; other files use OS default
  applications (Ctrl+Enter/File menu always offers external file opening). Directories navigate internally,
  macOS .app bundles launch. F3/F4 retain the internal viewer/editor.
- Bounded text/hex viewer with search/wrapping; UTF-8/grapheme editor with original
  menus/keys, guarded saves/open/close, incremental indexing, undo, find/replace,
  indentation and syntax colors. Internal clipboard and saved preferences.
- Calculator, ASCII/CP437, native system/memory information, Tetris and Star Sky.
- Ctrl+F7/File Find: case-sensitive Unicode patterns beneath the active directory,
  recursive/hidden options, files/folders/links, incremental results capped at
  10,000, Stop, skipped count/first error, Go To and regular-file F3/F4 actions.
  Alt+F7 remains quick search. Go To clears the destination filter and reveals
  hidden results. Native paths remain intact; directory links are not traversed.
- Panel → Calculate directory sizes: visible marked/highlighted directories;
  apparent bytes and file/dir/link/skipped counts in a snapshot dialog. Hard
  links count separately; links contribute their own lengths without following
  targets. Stop retains partial results; Recalculate starts a fresh snapshot.
- Ctrl+Q/Manager Quick view: inactive-panel overlay, 150 ms debounce, stale-read
  cancellation, text/hex preview, wheel scrolling, directory/link information.
  Close/Ctrl+Q/Tab restores the underlying panel; F3 opens the ordinary viewer.
  Preview reads reject final symlinks and do not enter viewer history.
  New tools are session-only; this batch added no dependencies or config keys.
- Ctrl+T / Manager → Directory tree: DN-style fold/location browser,
  native volume root and canonical initial location, one-level background reads,
  stable highlight position during loading, cached collapse/re-expansion,
  branch Refresh, local hidden toggle, arrows/pages/buttons/mouse/scrollbar.
  Enter opens in the originating panel; Cancel preserves both panels. Directory
  links are leaves; failed navigation retains the panel. No dependencies/config
  keys added. Reference: original TREE.PAS/English resources and RDN dirtree.rs.

- F2 / Utilities User menu: original >level nesting, ~hotkeys~, separators,
  local/ancestor/global definitions, F2 switch, F4 edit, reload after editing,
  Options definition entries. Shift+F2 now cycles sorting; document keys retain
  precedence. Starter definitions are created only on explicit Edit.
- Shared foreground command runner: reviewed native argv/context, whole-argument
  placeholders/visible marks, explicit shells only, interactive terminal handoff,
  Unix Ctrl+C handling, stop-on-failure and panel refresh. Bounded parsing and
  expansion; no new dependencies or desktop configuration keys.

- Read-only ZIP/TAR/TAR.GZ/TGZ browser: asynchronous bounded indexing, virtual
  folders, native member identity, mouse/keyboard navigation, parent/close,
  refresh/Stop, metadata and in-memory text/hex previews via the ordinary viewer.
  Panels remain untouched; no member extraction or virtual viewer history.
  Links/special entries are leaves; encrypted previews are refused. Unsafe paths,
  corrupt/truncated data, duplicates and changed sources are handled explicitly.

- Clean menus retain working DN actions, editor headings and supported aliases.
  Unsupported dropdown commands and empty Archives configuration are removed;
  Confirmation policy is explicitly read-only. Block exposes existing selection
  and clipboard actions; Paragraph is the sole intentionally dimmed heading.
  Unassigned editor function keys no longer advertise unsupported actions.
  No dependency/configuration/filesystem behavior changes.

- UI branding is Directory Navigator; CLI, About and system information derive their exact version from Cargo.
  About credits Dmitry Yarygin as author.
  Public documentation describes DOS Navigator inspiration; the app uses MIT licensing.

- Versioned UTF-8 settings store reads only config.conf and saves preferences on normal
  exit (System Setup opt-out). Save/Load desktop share its baseline. Unchanged
  files are skipped; external changes, lock conflicts, bad files and write errors
  are reported without silently overwriting them. Failed saves cancel exit.
  Atomic private staging, bounded reads and native bookmarks remain. TOML v2
  adds the toml dependency; other user-menu/association/score formats stay separate.

- Screen rest defaults to 10 minutes; setup includes 30/60-minute delays.
  Existing saved delays remain unchanged.

- Settings use config.conf only; config.txt is ignored with no fallback, migration,
  conflict checks or writes against that filename. Missing .conf uses defaults/
  first-run welcome. Existing locking/atomic saves/unknown-key handling stay intact.

- Bottom row is a Unicode command prompt with blinking cursor; native terminal
  execution reuses the existing runner. Pure cd navigates the panel; shell commands
  use the active directory. Session history, editing and single-line paste preserve
  modal/editor precedence; status notices no longer share the prompt row.

- Terminal teardown disables mouse/paste reporting before restoring input echo;
  mouse-initiated exits/handoffs drain a pending release and reset styles/cursor.

- --version/-V report Cargo’s package version without opening the UI or settings;
  version changes are made only in Cargo.toml. CLI help lists both flags.

- Main menus omit redundant Disk/Window headings; Directory tree stays under
  Manager, with Ctrl+T and Tab panel switching retained. ≡ labels are Refresh
  and Screensaver. Manager retains Swap panels without redundant Activate left/right
  entries. Keyboard/mouse navigation uses the reduced menu set.

### Validation
- Document-dialog shared controls: 506 tests pass on macOS ARM64 (one opt-in
  native Trash test ignored). The 144 document-dialog captures match pre-refactor
  cells, styles, hits and cursor positions in both palettes/languages at two sizes;
  the earlier 72 prompt/settings captures also still match. Regressions cover
  disabled search controls, forward/reverse traversal, Unicode paste isolation,
  undo retention, safe invalid guard focus, owner switching/retirement and immutable
  translated rendering. Formatting, all-target Clippy, release and no-default-features
  checks pass. A release PTY exercises Find/options/default, numeric Cancel,
  replacement Cancel/All, dirty-close Cancel/Discard without saving, viewer search,
  mouse Cancel after resize and terminal restoration using temporary fixtures.
  Windows/Linux validation was skipped; no CI workflow was started.
- Shared-control pilot: 502 tests pass on macOS ARM64 (one opt-in native Trash
  test ignored). The 72 pre/post dialog captures match cells, styles and mouse
  targets across both palettes/languages and 80×25/132×40. New regressions cover
  actual mixed native control traversal, disabled/default actions, modal identity,
  Unicode/paste limits, draft children, immutable translated painting and stale
  mouse targets. Formatting, all-target Clippy, release and no-default-features
  checks pass. A release PTY covers Unicode mkdir/help/cancel/create, Trash and
  permanent-delete cancellation, checkbox/default actions, nested keyboard/regional
  choices, resize and terminal restoration using temporary fixtures only.
  Windows/Linux validation was skipped; no CI workflow was started.
- F2 menu repair: 97 focused tests pass on macOS ARM64, covering native widgets,
  appearance, localization, menu visibility, user-menu safety and terminal frame
  comparisons. Formatting, all-target Clippy, release build and no-default-features
  check pass. An isolated release PTY verifies green selection, submenu open/back,
  Esc close and terminal restoration without running commands. Windows/Linux skipped.
- Dialog navigation: 494 tests pass on macOS ARM64 (one opt-in native Trash
  test ignored), including seven new isolated-fixture regressions for reverse
  traversal, disabled controls, highlighted Enter actions, draft cancellation,
  paste isolation and Tetris gravity suspension. Formatting, all-target Clippy,
  release build and no-default-features check pass. A release PTY verifies Tetris
  and settings forward/reverse navigation, Enter on Cancel/Skip, name cancellation
  without a score write, and terminal restoration. Windows/Linux validation skipped.
- Desktop refactor: pre/post captures match all cells, styles and mouse targets in
  40 scenes (80×25/132×40, both palettes), using fixed volume snapshots on the
  original HEAD and refactored code to avoid native-I/O timing noise. Identity,
  guard, replacement, file-switch failure and late-worker tests pass. All four Mac
  Cargo checks pass: 369 tests, one opt-in ignored; terminal restoration included.
  Native Linux/Windows execution was not performed; no CI was started.
- Grouped config/import: focused tests cover types/defaults/unknown values,
  recovery of invalid/old/empty/unversioned files without overwriting backups, native paths,
  TLV mappings/bounds/termination/duplicates, readonly source/cancellation/stale
  replies, unrelated live sorts, Apply/Cancel and resized mouse geometry.
  Config recovery adds collision, oversized, lock, read-only, symlink and
  save/reload regressions. All four Mac Cargo checks pass (364 tests, one
  opt-in ignored); Windows-target all-target Clippy passes.
  Native Linux/Windows execution remains untested.
  Release PTY reached preview Cancel/Apply and resizing, but full import workflow
  completion was blocked by test-shell cleanup in the sandbox; outside-sandbox run
  was declined. No GitHub workflow was triggered.
- Associations: 13 regressions cover parsing/limits/native argv, literal command
  execution/spawn errors, internal tools, directory/Ctrl+Enter precedence, stale
  replies, invalid-config recovery, safe definition editing/reload, archive
  override and English/Russian menu/mouse geometry at 80×25 and 120×40.
  macOS release PTY passed editor/viewer associations, literal external command
  handoff, definition Edit/Save/Reload, 80×25→120×40 resize and terminal restoration.
- Ten file-operation regressions cover queued/ancestor replacements, restored-mtime
  rewrites before and after move preflight, growing/shrinking inputs, batch retention,
  cancellation boundaries, overlapping selections and hard-linked native/fallback moves.
  Trash cancellation at entry notification never reaches the backend. macOS release
  PTY passed copy/collision refusal, move, permanent-delete Cancel/confirm, Unicode
  mkdir, 80×25→120×40 resize and return to the shell with terminal modes restored.
- Additional deterministic unit regressions: wildcard matcher versus an independent
  DP oracle, Unicode/history editing and bounds, panel/scroll geometry across small
  and resized viewports, score parser/ranking invariants, and owned staging cleanup,
  replacement races/no-overwrite publication. No new test dependencies.
- Tetris: final-score/name/leaderboard flow, Unicode editing/limits, positive-score
  qualification/ties, immediate saves independent of preference auto-save,
  corruption/read-only/link/lock failures, retry and concurrent-instance merging.
  macOS release PTY verified natural game over, Unicode name, top-ten display,
  immediate save/restart persistence, resizing, mouse Back and terminal restoration.
- Footer: selected bytes/counts, folders without recursion, filtered marks,
  unknown lengths, color roles, exact/compact capacity, unavailable states,
  native capacity errors, stale replies/throttling, 80×25/resize/mouse geometry.
  macOS release PTY verified no marks/two files/folder, free/total capacity,
  search handoff, directory changes, mouse selection and terminal restoration.
- Command tools: history bounds/dedup/filter/cancel, non-executing recall, mouse
  selection, modal precedence, Unicode/native clipboard failures and size limits.
  Release macOS PTY passed history menu/Alt+F8, recall without execution, copying
  names/paths, mouse Use/Cancel, resizing and terminal restoration.
- Localization: catalog parity/validation, Cyrillic mnemonics, regional settings
  round trips/defaults/Cancel, midnight/noon/offsets, native content preservation
  and manager/editor/viewer geometry at 80×25 and 120×40. macOS release PTY
  verified language preview/apply/cancel, clock ticks, prompts, editor replacement,
  resize, restart persistence and terminal restoration. Linux/Windows untested.
- Simplified-menu release PTY check passes remaining Alt menus, Refresh, immediate
  Screensaver, Manager tree, keyboard exit and terminal restoration at 80×25.
- PTY regression verifies fragmented/delayed SGR mouse releases cannot leak into
  the parent shell on click-to-quit; keyboard exit and subsequent shell input pass.
- Command tests cover Unicode editing/paste limits, shell plans/cwd, cd failures,
  history, panel/modal precedence and cursor visibility after resizing. Release
  macOS PTY passed execution/return, history, directory changes, Unicode resize,
  listing refresh and terminal/cursor restoration.
- Settings tests cover complete/native TOML round trips, unchanged exits, unknown
  keys, invalid/versioned/oversized files, symlinks/read-only errors, locks,
  concurrent changes, Apply/Cancel and exit recovery. Release macOS PTY passed
  two-run persistence, clock/sort reload, conflict recovery, mouse opt-out,
  80×25→120×40 resizing and terminal restoration.
- Draft-release workflow YAML/five-platform matrix and all shell steps validated
  locally. Ten stdlib Python tests cover versions/output metadata, collisions/API
  failures, root-only lockfile edits, binary-version checks, archive contents/modes,
  checksums and incomplete/tampered bundles. Rust policy tests enforce manual-only
  triggers and isolated draft-job writes. Isolated macOS ARM64 source override to
  1.2.3-rc.1 built with --locked, packaged and extracted; binary version/checksum
  verified without changing the development version. Unified release and
  separate build workflows pass YAML/shell/policy checks; all four local Cargo
  checks and eleven helper tests pass. No GitHub run/tag/release initiated here.
  User-reported prior run passed both Mac builds; Linux failed Clippy (fixed in
  terminal_exit). Updated remote workflows and Linux builds remain untested.
- Terminal-exit PTY waits tolerate transient empty reads while the shell lives,
  drain buffered output after exit, and fail with stage/status/escaped output.
  Shell handoff checks DN's exit code and exact terminal-mode restoration before
  verifying unchanged input; fragmented mouse-release checks remain mandatory.
  Five focused wait tests and 20 consecutive ARM64 mouse/keyboard PTY runs pass.
  No UI changes or CI bypass/retry; updated Intel run still required.
- Conf-only tests verify ignored/unchanged config.txt files (including broken
  links), .conf defaults/welcome, save/reload/unknown-key preservation and conflict
  safeguards. DOS score fixtures verify both record layouts, XOR/endian fields,
  CP437/CP866, stable duplicate/tie merging, unknown lines/name whitespace, modern
  round trips, retries, malformed/readonly/link inputs and unchanged original files.
  Release macOS PTY passes ignored txt + normal conf persistence and DOS fixture
  import/display/reopen without duplicates, with terminal restoration. A real
  user-supplied dn.tet has not been tested; other platforms remain untested.
- Welcome tests cover missing/existing/ignored-txt/invalid/inaccessible settings, CLI
  bypass, session-only dismissal, save-on-exit/restart behavior, modal isolation,
  locale/profile updates, mouse controls, screensaver suppression and small sizes.
  Release macOS PTY passes first/subsequent launches, Help/settings return,
  persistence, title close, manual reopening, resizing and terminal restoration.
- Classic DN defaults on all platforms and saved Mac/Auto choices round-trip.
  Release macOS PTY verifies Classic first start, switching to Mac in Settings,
  saved-profile restart, welcome/Help/mouse/resize and terminal restoration.
- Keyboard-profile tests cover missing/invalid configuration, Apply/Cancel and
  desktop persistence, original confirmations and unsaved guards, prefix input
  isolation, paste/mouse/focus changes, editor word movement and user-menu review.
  English/Russian labels and targets fit 80×25/120×40. Release macOS PTY passes
  Auto→Classic→Mac, saved/reloaded preferences, editor save/close, viewer wrap/search,
  copy cancellation, resize and terminal restoration.
- macOS ARM64: fmt check, Clippy (including all test targets) with denied warnings, 369 passing tests
  (one opt-in real-Trash success test ignored), release build.
- Menu tests enforce working entries, unique mnemonics, normalized separators,
  unchanged headings, Block selection/clipboard/undo, Paragraph styling and clock
  reservation; existing cascade/mouse/resize and confirmation/config tests pass.
- Release macOS PTY menu workflow passes all main headings, configuration
  cascades/read-only policy, editor Block keyboard/mouse actions, dimmed Paragraph,
  80×25→120×40 resizing and terminal restoration.
- Archive tests cover codecs, implicit folders, Unicode, links, unsafe paths,
  malformed/duplicate/encrypted/CRC data, limits/cancellation/deadlines, changed
  sources, truncated TAR, modal/mouse controls, resizing and panel restoration.
- User-menu tests cover format/limits/quoting, native argument bytes and shell
  characters, context/marks/filter rules, nesting/review/cancel/mouse/resize,
  edit/reload/invalid-file repair, F2 routing, stale tasks and failed commands.
- Directory-tree tests cover lazy loading, hidden/current ancestry, bounded scans,
  stable scroll anchoring, link cycles, failed/denied reads, retry/refresh,
  cancellation/stale tasks, menus, panel-state preservation, mouse and resizing.
- Existing tests cover Unicode/hidden patterns, limits, partial Stop/Close delivery,
  symlink cycles/hard links, permissions and missing/disappearing entries,
  result navigation, modal/mouse controls, debounce, restoration and resizing.
- Release archive PTY workflow passes ZIP/TAR/TAR.GZ browsing, mouse/parent
  navigation, text/hex previews and wrapping, link info, refresh, malformed-file
  errors, resize/title close and terminal restoration; no members written to disk.
- Release user-menu PTY workflow passes F2/nested hotkeys, review/Cancel/Run,
  native cwd/arguments, interactive input, Ctrl+C interruption, failed launch,
  F4 edit/reload, local/global switching, resize/title close and terminal restore.
- Release tree PTY workflow passes Ctrl+T, tree menus, branch folding,
  mouse selection/title close, Enter navigation, Refresh, hidden toggle,
  80×25→120×40 resizing, cancellation and terminal restoration.
- Earlier release PTY workflow passes recursive Find/result jump/F3, size recalculation,
  quick preview/wheel/toggle/Tab, retained Alt+F7, resize and terminal restoration.
  Earlier editor/file-operation, palette, clock, scrollbar and saver workflows pass.
- Real default-app opening verified on macOS. Successful real macOS Trash transfer
  remains unverified: sandbox failure; outside-sandbox test permission declined.
  Isolated Trash tests and settings/confirmation PTY workflow pass.
- GitHub Rust checks and Build all platforms are workflow_dispatch-only; no push,
  pull-request or scheduled triggers. A local regression test guards every workflow.
  No workflows have been executed remotely here. Build matrix: macOS ARM64/Intel, Linux x86_64/ARM64,
  Windows x86_64. YAML/matrix and exact Unix packaging step validated locally
  (clean archive, executable permissions and SHA-256). Windows packaging untested.
  Locked tests/builds, version smoke check and 30-day archives/
  checksums; these two existing workflows do not create releases or sign builds.
  Linux/Windows remain untested locally.

## Current limitations and next steps

- There is no transfer restart/resume journal or atomic publication of an entire
  directory tree. Crashes can leave staging files, completed portions of a
  transfer or incomplete new compatibility outputs. Cancellation retains completed
  work rather than rolling it back; cleanup removes only output DN still owns.
- Filesystem/driver limits still apply, including FAT32's approximately 4 GiB
  per-file limit. Copying does not explicitly preserve NTFS ACLs or alternate data
  streams on Windows. Read-back verification and atomic publication do not
  guarantee power-loss durability on every platform, filesystem or device.
- Ancestor/entry snapshots detect replacements between operation stages, but
  path-based recursion still has check-to-use races; full descriptor-relative
  traversal remains future hardening. Nesting beyond 512 in discovery is
  reported as skipped. Kernel I/O cannot be force-cancelled.
- Archives remain bounded: 64 GiB sources, 100,000 members, 200,000 virtual nodes,
  64 MiB tree metadata, 64 path levels and 4 KiB paths. TAR traversal and ZIP
  creation input are bounded to 64 GiB. ZIP supports Stored/Deflate and ZIP64;
  multi-volume/self-extracting layouts and duplicate names are refused. Nested
  browsing, moving members and link/special-file extraction are unsupported.
  RAR/7z solid archives may require decoding earlier entries, and library memory
  use is not a fixed total bound. Preview limits do not imply full validation of
  unseen data; authenticated encrypted ZIP reads have additional checks.
- Streaming viewing applies to regular disk files. Archive previews, PDF text
  extraction and formatted Markdown remain bounded; large disk Markdown uses
  source text. Editing is bounded in memory, not unlimited streaming. Unsupported
  encodings and unrepresentable output are rejected rather than guessed/replaced.
- Session snapshots cover panels and supported disk-file documents, not the
  entire running desktop. They are limited to 128 documents and share the 1 MiB
  configuration bound. Unsaved text is handled by save/discard guards and crash
  recovery, not session snapshots. Recovery does not restore undo history or
  guarantee every final keystroke.
- Published builds provide non-recursive Unix permission / Windows attribute
  editing and desktop text clipboard access with an internal console fallback.
  Command history is optionally persisted as plain text, off by default, as
  described above. DN's internal clipboard remains session-only. External
  commands run with the user's permissions; user menus do not emulate DOS batch
  syntax.
- Nearby remains directly connected LAN-only: no relays, internet probes, routed
  private-network/NAT exceptions or persistent trust. Multicast discovery can
  still require manual connection details, and a direct UDP path is necessary.
  Text is bounded to 64 KiB UTF-8 and requires peers supporting text sharing;
  there is no automatic clipboard synchronization, chat history or restart/resume.
- Linux Trash supports the home volume only. macOS Trash refuses undecodable
  names; Finder Put Back is not guaranteed. Restore through the desktop manager.
  Linux external opening needs xdg-utils and a desktop session.
- Suggested follow-up work: transfer interruption/recovery hardening, actionable
  bug-report diagnostics and broader desktop/console validation. These are
  candidates, not committed release promises.

## Build and run

Use the configured Rust toolchain and platform prerequisites from the README:

```sh
cargo build --release --locked
./target/release/dn --version
./target/release/dn
```

On Windows, use `target\release\dn.exe --version` and `target\release\dn.exe`.
If Cargo uses a custom target directory or explicit target triple, use its actual
release output path. Running a prebuilt binary does not require Rust; platform
runtime libraries and setup requirements still apply.
