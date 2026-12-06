# Directory Navigator

Native Rust terminal file manager inspired by DOS Navigator 1.51.
Original Pascal references are kept locally in `original-dn/` (excluded from Git).
Directory Navigator is licensed under the [MIT license](../LICENSE).

Install the latest published release from
[crates.io](https://crates.io/crates/directory-navigator) on macOS, Windows or Linux.

Desktop packages use the retro DN icon. The optional macOS `DN.app` can be
pinned to the Dock and opens a new Terminal window. Linux Debian/PPA packages
provide a terminal desktop entry; Windows MSVC executables embed the icon.
Cargo does not install shortcuts. See [desktop packaging](DESKTOP_PACKAGING.md)
for setup and platform differences.

**Linux audio is included by default. Install these build dependencies first:**

| Distribution | Required packages |
| --- | --- |
| Debian / Ubuntu / Linux Mint | `sudo apt install build-essential pkg-config libasound2-dev` |
| Fedora | `sudo dnf install gcc pkgconf-pkg-config alsa-lib-devel` |
| Arch Linux / Manjaro | `sudo pacman -S --needed base-devel pkgconf alsa-lib` |

Then install and run DN:

```sh
cargo install directory-navigator
dn
```

Cargo requires stable Rust and platform build tools. If `pkg-config` or ALSA is
reported missing, install the packages above and retry; `pkg-config --modversion alsa` checks that both are available. Other distributions need `pkg-config`, ALSA
headers and `alsa.pc` metadata. See the [installation prerequisites](../README.md#get-started)
for macOS and Windows, or install without audio using
`cargo install directory-navigator --no-default-features`.

Starts in the current directory. Minimum terminal: 80×25. Unicode names, native
paths, mouse menus, panel clicks, double-click opening and wheel scrolling work.
Ctrl+click marks files. F4 opens the native text editor.

## First start

Directory Navigator shows a Welcome page in the native Help window when `config.conf` does not exist. It lists the active profile’s controls, opening behavior and
current deletion mode. **Start**, Esc or the title close control dismisses it;
**Keyboard settings** and **Help** return to the welcome when closed. **≡ → Welcome…**
opens it again without changing panel state. Tab/Shift+Tab select the action links;
Enter or a click activates one. PageUp/PageDown and the mouse wheel scroll.
Welcome and Help share the centered 72×20 frame, colors and shadow; the footer
shows the controls for the active page. Both support resizing and the shared
Expand/Restore title button.

Dismissing the welcome writes no files. Normal settings saving on exit prevents
it appearing on later launches. If saving is disabled and no configuration exists,
it appears next time. Existing, invalid or inaccessible `.conf` settings do not
trigger it; settings errors are reported separately. Load desktop never triggers it.
There is no startup delay or splash timer. CLI help/version bypass the interface.

## Keyboard profiles

Keyboard-profile and regional choice fields use native Turbo Vision controls.
Left/Right or Space keeps the existing cycle behavior. Press F4, or click the
field's arrow, to open a choice list; arrows select and Enter or a click accepts.
Esc closes that list and restores focus to its parent. A choice updates the
dialog's draft; the parent dialog's OK applies it, and Cancel discards it.

When a dialog has an Enter-default action, its button is highlighted immediately
with the DN yellow caption and cyan pointers where space permits. Input fields
and lists keep keyboard focus. Selecting another button moves the highlight to
that button; unsaved-editor confirmation highlights its existing Cancel default.
Tab and Shift+Tab cycle forward/backward through enabled fields, lists and buttons,
wrapping at the ends. Enter activates the focused button, or the dialog's default
from a field/list. Space changes checkbox/radio options. Esc cancels the current
dialog and returns to its parent; previously completed operations stay completed.

**Options → Configuration → Keyboard shortcuts** selects **Automatic**, **Classic
DN** or **Mac-friendly**. Apply changes the profile immediately; Cancel preserves
it. Save/Load desktop and normal settings persistence include `[application]` with `shortcuts = "auto"`,
`shortcuts = "classic_dn"` or `shortcuts = "mac"` in `config.conf`. Missing values
use Classic DN on every platform, including macOS. Explicitly saved choices are
preserved. Automatic remains available and selects Mac-friendly on macOS, Classic
DN elsewhere. Select Mac-friendly explicitly when preferred, including over SSH.

The Mac profile uses **Ctrl+O, release, then another key**. `^O` in menus and
function bars means this prefix. A context guide appears while waiting; Esc
or a mouse click dismisses it without editing text. In the file manager,
Ctrl+O twice reveals terminal output; the existing letter/number sequences remain.
Text prompts retain their normal input behavior. Existing DN and modern Ctrl aliases remain
available; Command stays with the terminal, and no terminal settings are modified.

| After Ctrl+O | File manager |
| --- | --- |
| 1 … 9, 0 | F1 … F9, F10: Help, User menu, View, Edit, Copy, Move, MkDir, Trash/delete, Menu, Quit |
| S / F | Quick filename search / recursive Find |
| I / Z | File information / Sort menu |
| B / L / E | Bookmarks / filename filter / columns |
| H / J / A / V | Command / directory / edit / view histories |
| O / P / Y | OS default application / list export / Tetris |
| K / M / R | Keyboard settings / menu / refresh |
| Ctrl+O | Reveal terminal output (Ctrl+O twice total) |
| Space | Mark highlighted entry, even when ordinary Space selection is disabled |
| Up / Down / Left / Right | Page up / page down / first entry / last entry (also `[` / `]` / `,` / `.`) |

The editor retains the same numeric function-key meanings: **2 Save**, **3 Open**,
**6 Duplicate**, **7 Find**, **0 Menu**. Letter alternatives: **A Save As**, **W Close**,
**X Quit DN**, **N Next match**, **P Reverse**, **R Replace**, **G Go to line**, and
**C Clear selection**. Ctrl+S/F/G/Z/Y/C/X/V keep their existing editor meanings.
After Ctrl+O, Left/Right moves by words; add Shift to the arrow to select.
Up/Down (or `[`/`]`) page, `,`/`.` move to line start/end, and H/E (or `<`/`>`) to document start/end.
Open, Close and Quit retain unsaved-change guards.

In the viewer, **2 Wrap**, **3 Close**, **7 Find**, **0 Quit DN** follow the existing
function keys; **N/P** continue/reverse search and **W** closes. The prefix does
not change controls in games or text-entry dialogs. In the user menu, Ctrl+O then 2 switches global/local, 4 edits its definition, R reloads and W returns/cancels; commands still require Run confirmation. Use ordinary arrows, Tab,
Enter, Esc and the existing clickable controls there.

The control tables below describe the Classic DN keys, also retained as aliases.

Enter or double-click browses ZIP/TAR/TAR.GZ/TGZ archives inside DN; other files
use a configured custom association, or open in the operating system's default
application. The optional TXT viewer preference described below takes precedence
for `.txt` files. Custom associations can also override archive opening. Ctrl+Enter
or File → Open with default app always bypasses custom rules and archive browsing.
F3 explicitly opens DN's viewer; F4 explicitly opens DN's editor. Ordinary
directories stay inside DN. Links to files open externally, links to directories
navigate normally, and broken links report an error. On macOS, `.app` bundles
launch instead of being browsed as directories.

Opening uses macOS `/usr/bin/open`, Linux `xdg-open` (requires xdg-utils and a
desktop session), or Windows ShellExecute. Native paths are passed directly,
without shell command substitution. Launching is asynchronous; opener errors
are reported in DN without falling back to the viewer/editor.

### Open TXT files in the internal viewer

Enable **Options → File Manager → Setup → Open TXT files in internal viewer**
to open regular disk `.txt` files in DN's viewer with Enter or double-click.
Matching ignores case, so `.TXT` works too. The option is available on Linux,
macOS and Windows and is off by default. It applies only to the current file,
regardless of marks, and takes precedence over custom `.txt` associations.

**Ctrl+Enter / File → Open with default app** always uses the system application.
F3 and F4 keep their explicit viewer/editor actions. Other extensions, directory
navigation, links and archive-member opening keep their existing behavior.
The viewer retains its usual encoding selection, search, wrapping and size limits;
an internal opening error does not launch an external app automatically.

The checkbox uses the normal settings draft: OK applies it, while Cancel or Esc
discards changes. Persistence follows Save settings on exit and Save desktop.
The saved boolean is `open_txt_in_viewer` in `[file_manager]`; older configuration
files without this key load with the option off. No configuration-version change
is needed.

### Custom file associations

Use **Options → File associations → Edit associations…** to edit
`associations.conf` beside `config.conf`. Only this global file supplies rules;
files inside browsed directories cannot change launching behavior. The first Edit
creates a commented template without enabling any rules. Save and close the editor
to reload automatically, or use **Reload associations** after an external edit.
Rules also load at startup and with Load desktop.

```conf
.txt = @editor
.log = @viewer
.bin = @hex
.zip = @default
.md = code --wait %f
```

Match the final extension, case-insensitively; `<none>` matches extensionless names.
`@viewer`, `@hex`, `@editor` use the built-in tools; `@default` uses the OS opener.
Directories, symlinks and macOS application bundles retain their normal behavior.
F3/F4 always use DN's viewer/editor, independently of these rules.

External targets use an executable followed by arguments. Quotes group arguments;
`%f` is the full native file path, `%d` its directory and `%n` its filename stem.
Each placeholder must occupy a whole argument, for example `tool --file %f`.
Unlike RDN's textual command substitution, these values remain separate native
arguments. No shell, wildcard or environment-variable expansion is implicit.
Use an explicit shell for scripts or pipelines. Commands run with your permissions
in the active directory using the existing terminal handoff; Enter returns to DN.

Limits: UTF-8 configuration, 64 KiB, 128 unique rules, 256 arguments per rule.
Duplicate extensions and invalid rules report errors; Ctrl+Enter remains available
for the OS default. Failed custom commands do not silently launch another tool.

Directory names appear without a leading slash. While browsing, both panels
refresh quietly in the background roughly every two seconds. Surviving marks,
the highlighted filename and scroll position are retained where possible.
If the displayed directory is removed, DN shows its nearest existing parent
and reports the recovery. Menus/dialogs defer automatic updates; Ctrl+R requests
an immediate refresh.

| Key | Action |
| --- | --- |
| Tab / Shift+Tab | Switch panel |
| Arrows, Home/End, PgUp/PgDn | Navigate |
| Enter / Backspace | Open directory, archive or default application / parent directory |
| Ctrl+Enter | Open with OS default application (also in File menu) |
| Insert / Space | Toggle mark and advance |
| Shift+arrows / PgUp / PgDn / Home / End | Mark traversed entries while navigating; existing marks remain |
| Ctrl+A / Ctrl+U | Mark all / clear marks |
| + / - | Select / unselect group by name pattern |
| Alt+Backspace | Directory history (session only) |
| Alt+PageUp / Alt+PageDown | Edited / viewed file history (session only) |
| Ctrl+1…9 / Alt+1…9 | Set / go to directory bookmark (also Panel → Quick directories) |
| Alt+Delete | Apply a cached filename filter; empty or * clears |
| Ctrl+K / Ctrl+B / Alt+Y | Calculator / ASCII–CP437 table / memory information |
| Ctrl+C / Alt+L | Compare directories / export file list |
| Ctrl+F7 / Ctrl+Q | Recursive Find / opposite-panel quick view |
| Alt+E / Alt+K | Read-only file information / column presets |
| F1 / F2 / F3 | Help / user menu / text or hex viewer |
| Shift+F2 | Cycle sorting (Name → Extension → Size → Date) |
| F5 / F6 | Copy / move marked items (or current entry) |
| Shift+F6 | Rename in current directory |
| F7 / F8 | Create directory / confirm move to Trash (default) |
| F9 / F10 | Menu / exit |
| Alt+F/U/P/M/O | File / Utilities / Panel / Manager / Options |
| Alt+X | Exit |
| Alt+0 | Open the session window list |
| Ctrl+F3 / Ctrl+F4 / Ctrl+F5 / Ctrl+F6 | Sort by name / extension / newest date / largest size |
| Ctrl+H / Ctrl+L / Ctrl+R | Toggle hidden / go to directory / refresh |
| Esc | Close viewer/dialog or cancel operation |

Independent tools are desktop windows: Directory Tree, Find/results, Directory
Sizes, file information, Calculator, character table,
system/memory information, bookmarks, histories and standalone Help. They remain
open when you switch away. Reopening activates the existing tool;
file-information windows distinguish file paths. Navigation and View/Edit retain
the originating tool's selection and results. Quick directories closes after
Go To successfully navigates its source pane; empty slots or failed navigation
leave the window available for another choice.

Click an exposed window to raise it; the first client click activates without
operating a control. Clicking exposed file-manager background focuses the panes
without covering floating windows. Alt+F6 / Alt+Shift+F6 cycle in creation order;
Ctrl+Tab / Ctrl+Shift+Tab also work when the terminal reports their modifiers.
Ordinary Tab still navigates controls. Alt+0 opens the window list. The manager
remains first; closing a window returns to the most recently used live window.

Tools, Tetris and Music Player expose the main DN menu. Editors/viewers keep their
own menus. Main-menu file/panel actions target the manager's current pane. F6 and
Shift+F6 keep their Move/Rename meanings in that pane. Settings, confirmations,
Copy/Move forms, destination pickers and Tetris pages still block switching.
Help from a blocking form stays with that form; ordinary Help is a switchable
window and closes with its originating document if that document is retired.

File → Find searches filename patterns beneath the originating directory, with
subdirectory and hidden-entry options. Advanced criteria include literal UTF-8
content, optional case matching, entry type, minimum/maximum byte size and
inclusive modification dates. Sizes accept bytes or K/M/G (1024-based); dates
use YYYY-MM-DD in UTC. Blank fields are unrestricted. Content matching uses
Unicode lowercase when Match text case is off; it is literal, not regex.
Alt+F7 remains cached quick search.
Results arrive in the background; Stop retains partial results and Close cancels.
Enter/double-click jumps to the containing folder and highlights the result;
F3/F4 view/edit regular files, starting at the first matching line when content
was searched. Existing editor/viewer file limits still apply. New search returns
to the retained criteria. Jumping clears that panel's filename filter and
reveals hidden results when necessary. Patterns are case-sensitive Unicode `*`/`?`.
Results stop at 10,000; skipped paths and the first error are reported. Traversal
does not follow directory links and reports nesting deeper than 512 as skipped.
Content reads use bounded buffers, reject special files/final symlinks, check
cancellation between chunks and report files changed during reading as skipped.

Panel → Calculate directory sizes snapshots visible marked directories, or the
highlighted directory. It reports apparent bytes, file/directory/link counts and
skipped entries without changing listing columns. Hard links count separately;
links contribute their own metadata length, without following targets. Partial
totals are labelled. Stop/Close are available; Recalculate starts a fresh snapshot.

Manager → Quick view (Ctrl+Q) previews the highlighted entry over the inactive
panel after a short debounce. Its directory/cursor/marks/layout remain intact.
Wheel over the preview to scroll; F3 opens the ordinary full viewer. Ctrl+Q or
the title close control restores the panel; Tab closes preview and switches.
Directories/links show information without recursive reads or link-target
previews. Existing text/hex preview limits apply; preview reads do not enter
viewer history. These tools are session-only and add no configuration keys.

Copy/move dialogs default to the other panel's directory. A typed path is
relative to that base unless absolute. A single item can use a new destination
name; multiple items require an existing destination directory. Copy and
Move/rename use DN's expanded dialog with these supported choices:

- **Ask before replacing** (default): merge existing directories and ask about
  conflicting files. Choose Replace, Skip, Replace all, Skip all or Cancel; the
  “all” choices apply only to this transfer. Skip is initially focused.
- **Refuse existing destinations**: reject existing top-level destinations before
  publication. Existing folders are not merged under this explicit policy.
- **Skip all existing files**: skip existing top-level files and folders as a whole,
  without merging. Transfer Center records skips; skipped sources remain.
- **Check free disk space**: estimate regular-file lengths before writing. This is
  advisory: filesystem overhead and later space changes can still cause errors.
  An unavailable space reading stops the operation before writing.
- **Verify disk writes**: read back and compare copied file bytes before completion. Compatibility copying always verifies new files, even when this option is off.
- **Remove source files (Copy only)**: force verification, copy the whole selected
  batch, then use the guarded move cleanup. A failed or cancelled copy retains its sources;
  errors during cleanup retain remaining sources and completed destinations.
- **Tree**: choose a directory without navigating either panel. The history arrow
  or **F4** recalls up to 16 attempted destinations for this session. **F1/Help**
  explains the options. Child dialogs return to the current draft.

Append, refresh and description copying remain unavailable. Replacement requires
explicit confirmation under Ask; Refuse/Skip never replace existing destinations.
Links, file/directory mismatches and changed destinations are refused. Move/rename
also defaults to Ask and offers explicit Refuse/Skip policies.
Its **Remove source files** box is checked and locked, so the operation stays a
move. **F6** uses the other panel's directory; **Shift+F6** uses the active panel's
directory for renaming. Both dialogs share destination history, as in DN.

Move/rename prefers native exclusive rename. Its space check runs only when
copying is required; a native rename needs no copy capacity. Selecting **Verify
disk writes** copies and verifies bytes even on the same volume, then uses guarded source
cleanup after the whole copied batch succeeds. Cancellation/errors keep completed
native renames and published copies; there is no automatic rollback.

Publication follows the mounted volume's capabilities, not its format name.
DN uses native capability information or bounded private probes and caches results
only for the current transfer. Supported volumes retain staged publication.
Unknown capabilities keep the staged path; permission, read-only, space and I/O
errors never select a faster copying mode.

When neither exclusive rename nor hard-link publication is available, new files
are copied directly into exclusively created destinations and always verified.
This avoids writing the file twice on the destination volume. Existing targets
still require approval and use staged replacement. Normal failure or cancellation
removes incomplete output only while DN still owns it. A crash or power loss can
leave a new compatibility output incomplete; check it before retrying.

Copied metadata is limited to what DN and the mounted driver support. Explicitly
unsupported optional Unix permissions, timestamps and extended attributes do not
abort the data copy; real permission and I/O failures remain errors. FAT32 has an
approximately 4 GiB per-file limit, while exFAT supports larger files. NTFS ACLs
and alternate data streams are not explicitly copied by DN's Windows backend.
Atomic publication and read-back verification do not guarantee survival of power
loss. A failure after publication retains completed output and reports its result.

Copy and Move open the **Transfer Center**, a switchable desktop window. One
transfer runs at a time; additional requests join its queue. Browse, edit and
switch windows while it runs. **Manager → Transfers…** or the clickable status
beside the command line reopens the session's results. Esc, the title close
control and Close hide the window without cancelling work.

Select a request to see its phase, current path, item/skip counts, bytes and
elapsed time. The native progress bar uses estimated totals where available;
large, unreadable or changing trees can have unknown totals. Speed counts source payload bytes once; verification and publication retries do
not add bytes, and native renames do not count as copied data. Remaining time is shown only when meaningful.
Enter opens details; F1 opens Help. Cancel selected requests cancellation of
active work and waits for acknowledgement, or removes a queued request without
writing. Errors and cancellation pause the queue; Continue queued starts waiting
requests without retrying failures. Completed work is retained.

**Open destination** opens an unambiguous local directory in the currently active
file pane; a file target opens its parent and highlights the file if still present.
The opposite pane and Transfer Center document remain intact. Remote outgoing and
ambiguous destinations are unavailable. **Copy details** copies the same localized
status, paths, progress, original errors, warnings and known outcomes shown by
Details, using the OS clipboard with the existing internal fallback. These actions
also work on retained finished entries; they do not retry transfers.

The queue is session-only: up to 64 active/pending requests, 100 finished
summaries and 100 skip/error details per request, with omitted-detail counts.
Queued roots and destination mappings are revalidated before execution. Directory
contents are inspected when execution starts, rather than frozen at queue time. A
completion refreshes affected locations without changing foreground focus or
unrelated selections. Delete, Trash and Mkdir keep blocking progress dialogs and
remain unavailable while transfers are pending. Editor saves retain their normal
independent safeguards.

Quitting with transfers pending offers **Wait and quit**, **Cancel transfers and
quit**, and **Return to DN** (the default). Cancellation waits for the worker;
failure while waiting aborts exit. Dirty-document review, recovery and settings
save checks still apply. No transfer queue is restored after restarting DN.

Moves prefer native no-overwrite rename, with a copy fallback when needed.
Symlinks are copied as links and are not recursively traversed. Copy metadata
support varies by platform. File conflicts ask **Replace / Skip / Replace all / Skip all / Cancel** by default,
with Skip initially selected. All choices apply only to that transfer. Existing
folders merge recursively and retain unrelated files. Explicit Refuse and Skip
policies still refuse or skip existing selected folders as a whole. Type conflicts,
links and special destinations are not replaced. No automatic retry or concurrent
transfers are introduced. Pending decisions appear in Transfer Center; an inactive
transfer never interrupts an editor. Open its details to answer. Esc cancels the
transfer and keeps completed files. Replacement contents are staged before publication.

F8 and Delete move items to Trash by default, with confirmation. Change
**Options → File Manager → Setup → Move deleted files to Trash** to select
permanent deletion instead; confirmation remains mandatory. Save/Load desktop
persists the choice. Older desktop files default to Trash. Confirmation windows
state which mode will run; changing settings does not change an open confirmation.
Trash failure never falls back to permanent deletion. Cancellation stops between
items; completed items remain in Trash. Restore using your desktop file manager.

macOS uses native NSFileManager through the `trash` crate (no Finder automation
or external command); Finder's Put Back availability varies, so restoration may
require dragging the item out of Trash. Unrepresentable native paths are refused.
Linux uses FreeDesktop home Trash with original-path/date metadata and exclusive
rename; cross-volume Trash is currently refused rather than copying/deleting.
Windows uses native Recycle Bin operations. Linux/Windows runtime behavior has
not yet been validated here. No in-app restore browser or empty-Trash action.

White directories, green executables, cyan source, magenta archives, red media,
blue links and yellow marks use the DOS-derived palette. Actual ANSI shades
follow terminal preferences; high background intensity is steady, not blinking.

The viewer uses bounded previews up to 64 MiB / 1,000,000 lines and streams
larger regular disk files through bounded windows. Very long lines are clipped;
binary files display in hex. Arrows/page keys scroll; Esc or
the Close button returns to panels. Preferences save automatically on normal exit by default.
Options → Save desktop saves immediately; Options → Configuration → System Setup
can disable saving on exit. Save desktop also stores this opt-out. This saves
preferences, editor options, bookmarks, panel layouts/sorts and the selected
session snapshot (see below). Histories are not persisted. Cancelled dialogs do
not save their draft changes.
Options → Load desktop reloads those preferences. Options → Configuration
contains System Setup, Interface and the read-only Confirmation policy. Options → File
Manager contains Setup and Highlight Groups. Enter applies setup changes;
Esc/Cancel discards them. Menus follow `dlgMainMenu` in the original English
resource, with cascades, mnemonic letters and aligned shortcuts. Dropdowns show
implemented commands; unsupported placeholders are omitted. Arrow keys navigate;
Right opens a submenu, Left/Esc
returns, and letters activate the highlighted mnemonics.
Defaults load from XDG_CONFIG_HOME/dn/config.conf, HOME/.config/dn/config.conf,
or APPDATA/Directory Navigator/config.conf on Windows. Only `config.conf` is loaded;
`config.txt` is ignored and never read, migrated or modified. Without a `.conf`
file, defaults and the first-run welcome apply.
The UTF-8 TOML file requires `config_version = 2`, grouped sections and lossless
native bookmark encoding. Unknown TOML values are kept. Invalid contents are preserved under an `_old_`
prefix and defaults load; inaccessible files still report errors.
Writes use a private sibling file and atomic replacement; read-only files and
symlink destinations are refused. A short-lived `config.conf.lock` coordinates
saves, and external changes require Load desktop before saving again. If a crash
leaves a lock, remove it only after confirming no other copy is saving.
Save failures cancel exit and retain the session; retry or disable saving on exit.
Unchanged files are not rewritten. Force-killing the process does not save changes.

Group selection matches visible files and folders in the cached listing, without
recursion. `*` matches any sequence; `?` matches one Unicode scalar character.
Matching is case-sensitive; `*.*` requires a dot. Existing unrelated marks are
preserved. Undecodable native names match universal `*` and remain selectable
with Insert; other patterns skip them.

File Attributes / Info reads fresh metadata in the background, without following
the selected symlink. It shows exact bytes, local modification time with UTC
offset, permissions and the link target. Arrows/page keys scroll, Left/Right
reveals long paths, Home resets scrolling, and Enter/Esc/Close dismisses it.
Choose **Edit attributes…** in Properties to edit the current entry. On macOS/Linux,
the checkboxes control owner/group/other read, write and execute permissions;
ownership and special bits are preserved. On Windows they control Read-only,
Hidden, System and Archive, preserving other flags and NTFS access permissions.
Apply changes only the selected entry, never its descendants. Cancel/Esc discards
unapplied changes. Links and special files are not editable. Access failures are
reported, and changed/replaced entries must be reopened before applying. macOS
requires permission to open a metadata handle; completely inaccessible entries
remain informational. Linux uses a pinned O_PATH handle and requires `/proc` for
applying changes.

Setup columns and Options → File Manager → Column defaults open the same
two-panel preset dialog. Name only, Name + Size, and Name + Size + Modified
preview immediately; Cancel restores both panels. Dates include time when a
panel's inner width reaches 50 columns. Large sizes use compact units; file
information retains exact bytes. Save/Load desktop stores both presets; old
configuration files default to Name + Size. Chrono provides local date formatting.

Validation: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`,
`cargo build --release`. Testing so far is on macOS ARM64 only.

Ctrl+C / Panel → Compare directories keeps the quick comparison of visible cached
file metadata and its marking rules. Choose **Report…** for a separate read-only
directory comparison window: it recursively compares regular-file bytes, includes
hidden entries regardless of panel filters, and lists left-only, right-only,
different, identical and unexamined entries. Empty directories are included;
links and special files are not followed or compared. File/directory conflicts
are differences. Names are compared exactly, including case; metadata such as
permissions and timestamps is not part of byte equality. This is a snapshot, not
a guarantee against changes after the scan.

The report uses bounded background work (20,000 entries, 512 directory levels).
Stop or the first Esc stops scanning and retains partial results; another Esc
closes the report. Closing the title control cancels its work. Open left/right
navigates that pane to the selected result; Enter/double-click prefers the left
side when present. The report remains open and the other pane and marks stay
unchanged. Navigation can be affected by the pane's existing filter or hidden-file
visibility. No synchronization or file changes are performed.

Utilities → **Plugin diagnostics…** opens a separate read-only snapshot of plugin
enablement, build availability and detected FFmpeg/FFprobe and DOS emulator
versions/paths. Explicit opening/Refresh runs the existing bounded version probes;
it does not launch a game, open audio devices, start receivers, change pairing or
verify hardware encoders. Bluetooth device state remains explicitly unprobed;
use Refresh in Bluetooth transfers to check paired devices. Hardware encoder checks
remain in Video Merge Settings. Missing tools and configured-path failures retain
their causes, with setup guidance. Scroll or pan to read long paths and messages.
Individual plugin windows also show requirements and next steps. An unchecked tool
is not reported as missing: use DOS launcher's checks or Video Merge Settings to
verify it. Video Merge Help retains tool-check causes and configured paths.
Bluetooth lists paired devices after Refresh and shows platform setup guidance;
an empty list alone does not prove a broken adapter. APK Tools… distinguishes
missing paths from unverified configured paths and explains optional SDK/JDK roles.
Music Player builds without audio explain the required build in both window sizes.
List export refuses existing destinations and paths that cannot be represented as UTF-8 lines.
Like saving a new editor file, complete list publication requires filesystem hard-link support.

Utilities also provides separate System Information and Network Information windows.
Information dialogs are read-only snapshots;
Refresh updates them. Unsupported or denied native fields display their errors.

System Information → **Report…** opens a bounded, scrollable report snapshot.
Review it before **Copy report**; **Back** or Esc returns to System Information.
Personal paths are hidden unless **Include personal paths** is selected, and
reopening the report resets that choice. Connection details, credentials,
command history and raw external causes are never included, even with paths
shown. Only the last file-operation's typed error and recorded counters are
summarized. Plugin entries describe enabled/compiled states; the report does not
probe tools or devices. Use Plugin diagnostics for executable checks and
Transfer Center Details for original local causes. Copy uses the OS/internal
clipboard bridge. The report is session-only and is not sent automatically.
Calculator and character-table Copy share the editor's system/internal clipboard (Ctrl+V).

The character table (Ctrl+B) uses Turbo Vision's native Table control. Choose
ASCII or DOS CP437, then use the arrow keys or click a cell. Home/End select the
first/last byte; PageUp/PageDown move through rows. Tab moves between the grid,
page choices, Copy and Close. Byte values, Unicode code points and UTF-8 bytes
appear below the grid. ASCII controls cannot be copied; CP437 displays the DOS
font symbols for low bytes. Each page remembers its selection during the session.

The calculator (Ctrl+K) has a compact DN-style expression field and a five-row
result box: DEC, HEX, BIN, OCT and EXP. Choose a row, then Copy or Ctrl+C. EXP is
approximate scientific notation with 15 significant digits; DEC keeps exact
64-bit integers. Long values are shortened on screen but copied in full.
The arrow beside the expression opens session history; choosing a previous
expression does not evaluate it. Up/Down in the field still recall history.
Tab/Shift+Tab move focus, Enter evaluates, F1 opens calculator help and Esc closes
history first, then the calculator. Other utilities retain their existing layout.

Text viewer: F2 wraps, F7 searches the loaded preview, Shift+F7 continues and
Ctrl+F7 searches backward. Search and wrapping are disabled in Hex view.
Filters preserve excluded marks; file operations/export use visible marks only.
Bookmarks persist only when explicitly saving the desktop.

**Options → File Manager → Highlight groups** defines five ordered filename
rules. Enable a group, edit semicolon-separated Unicode `*`/`?` masks and choose
a foreground color (0–15) with arrows, Space or a click. Matching ignores case;
the first enabled matching group wins. Unmatched files retain their existing
type colors. Folders/links, marks and the active selection retain priority.
Group foregrounds use the current terminal palette and preserve the configured
panel background. The global Highlight file types switch controls both built-in
and custom rules. Defaults resets the five sample groups to disabled; OK applies,
Cancel/Esc discards the draft. Accepted rules save with the existing settings
flow in TOML v2; old configurations retain their existing file colors.

DN colors use fixed terminal color indices, with gray panels and red/gray
function bars by default. **Options → Colors** follows DOS Navigator’s group/item
layout: choose an implemented component and item, then edit its foreground and
background in the 4×4 color grids. Changes preview immediately; the sample shows
the selected attribute. Tab/Shift+Tab changes controls, arrows navigate lists or
color grids, and Enter activates the focused button (otherwise OK). G/I focuses
the group/item list; F/B focuses foreground/background. Lists support scrolling.
**Color** restores DN defaults; **B/W** and **Mono** provide grayscale presets.
**Default colors set** restores all default UI attributes. OK keeps the changes;
Cancel, Esc or the close icon restores the complete previous color table.
Save desktop or normal exit with Save on exit persists accepted colors in the
existing configuration. The former Classic/Terminal selector is removed; older
`palette="terminal"` settings load DN defaults. VGA hardware palette controls and
blinking are omitted. Interface → Show clock controls the upper-right clock.

Screen savers: Options → Configuration → Screen savers follows DN 1.51 with
**Selected savers** on the left, **Available savers** on the right, and **Add / Remove**
between them. The four built-in effects are available on macOS, Linux and Windows:

- **Star flight** (formerly Star Sky): accelerating stars moving out from the center.
- **Flash-light**: a moving light reveals a frozen snapshot of DN on a black screen.
  Resizing clips or pads that same snapshot; it never follows live file/editor changes.
- **Clock**: moving local `HH:MM` time in 24-hour format, with a blinking colon.
- **Blackness**: a plain black screen.

Add appends the highlighted available effect without duplicates; Remove deletes the
highlighted selected effect. Each automatic or manual start randomly chooses one
of the selected effects; repeats are possible. An empty selection disables automatic
screen rest, and a manual start explains where to select an effect. External DOS
`SSAVERS/*.SS` programs and hardware mouse-corner controls are not supported.

Tab / Shift+Tab moves between controls; arrows select list entries; Insert / Delete
adds / removes. **Preview** (P) shows the last highlighted effect from either list,
even if it has not been added. F1 or Help explains the controls. OK applies the draft;
Cancel, Esc or the close button discards it. Preview does not apply or save changes.
Never / 1 / 2 / 5 / 10 / 30 / 60 minute idle delays remain available. Existing settings
without a selected list retain Star flight and their previous delay; new settings
default to Star flight and 10 minutes. Save desktop or normal exit with Save on exit
persists accepted choices. The ≡ menu’s Screensaver starts screen rest immediately.
Any key, paste or mouse input dismisses it and is consumed. Idle activation waits
until jobs, games, menus and dialogs finish; editor/viewer contents are preserved.

Panel scrollbars reserve a fixed right-hand column in Brief and Details layouts.
The marker tracks the highlighted entry, like original DN. Click arrows to move,
click the track to page, or drag the marker; the wheel moves three entries.


### Directory tree and disk usage

Directory tree: Ctrl+T, Manager → Directory tree.
Arrow keys navigate; Right/+ expands, Left/− collapses or selects the parent,
and Space toggles a branch. Enter or double-click opens the selected folder in
the originating panel. Ctrl+R/Refresh rereads the selected branch; Ctrl+H/Hidden
changes visibility inside the tree. Tab selects buttons; Esc/Ctrl+F4 or the title
close control cancels. Wheel, branch markers and scrollbar arrows/track work by
mouse. Branch loading preserves the highlight's screen position.

The tree follows original DN's folding/location controls with a modern lazy
browser: one-level background reads, native volume roots and paths, bounded
10,000-directory branches/20,000 cached children, and cancellation on close.
Directory links are leaves; Enter follows one explicitly. Initial location resolves
path aliases. Errors stay visible and can be retried. The tree is session-only;
no persisted disk-wide cache, recursive expansion, mutations or drive selector is added.

The header shows **Volume available / total** for the selected directory, read in
background independently of folder analysis. An unavailable capacity query does
not prevent browsing. This is filesystem capacity, not a calculated folder size.

**Analyze / F5** explicitly scans the selected real directory. Hidden files count
regardless of Ctrl+H. Each directory row gains an apparent size and a bar relative
to its parent's measured total; the summary includes direct files/links that have
no directory row. Hard links count separately. Link metadata contributes its own
length; directory links and Windows directory reparse points are never followed.
Other filesystems are excluded, so a scan of `/` does not silently scan mounted
external or network volumes. Skipped entries and excluded mounts are separate
counts; partial totals are lower bounds, not allocated or reclaimable space.

**Order: Name / Size (F6)** sorts siblings while preserving hierarchy and the
highlighted path. Size ordering is applied after completion or cancellation,
not on each progress event. While scanning, Analyze becomes **Stop**. Esc stops
the scan first; a subsequent Esc, Ctrl+F4 or the title close control closes the
tree. Completed/partial results survive navigation inside the open tree; Enter
still opens the selected folder in the originating panel. Starting a new analysis
replaces the previous snapshot. Refresh marks intersecting snapshots stale;
visibility and ordering changes do not launch another analysis. A `~` before a
row size means partial or stale. F1 shows analysis help and any first error.

Analysis retains at most 20,000 directory records, traverses at most 512 levels
and uses bounded event batches. Record exhaustion stops the scan; depth/access
failures and exclusions propagate partial status to ancestors. Cancellation
checks occur between entries; an operating-system I/O call may still take time
to return. Results are session-only snapshots, not a live filesystem watcher.


User menu: F2 or Utilities → User menu. Like original DN, `dn.mnu` uses
`>1` headings, `>2` submenus (up to eight levels), `~letter~` hotkeys and `;`
comment lines. `>1 -` creates a separator. Arrow keys/Enter and mouse clicks
navigate; Left/Esc returns. F1 shows help. Within the menu, F2 switches between
local/global definitions, F4 edits the definition and Ctrl+R reloads it. Options
also provides Global/Local menu definition. Editor/viewer function keys retain
their existing meanings.

The nearest `dn.mnu` in the active directory or its ancestors takes precedence;
the global fallback is `dn.mnu` beside `config.conf`. Missing definitions show
built-in examples without creating files; F4 creates a missing definition
exclusively. Existing definitions use the editor's guarded save flow and reload
after closing. Invalid definitions remain editable. Menus must be UTF-8 regular
files (not symlinks), at most 128 KiB/256 items/32 commands per action.

Example for macOS/Linux:

```text
>1 ~F~ile tools
>2 ~L~ist marked paths
printf '%s\n' '{selected}'
>2 File ~i~nformation
ls -ld -- '{file}'
>1 -
>1 ~P~rint directory
printf '%s\n' '{dir}'
```

Each command line is an executable and separate arguments. Single/double quotes
group arguments; backslash escapes quotes, backslash or unquoted whitespace.
Placeholders occupy whole arguments: `{file}`, `{name}`, `{dir}`, `{other_file}`,
`{other_dir}`, `{selected}`, `{other_selected}`, `{shell}`. `{selected}` expands to visible marked
entries in listing order, falling back to the highlighted entry; `..` is excluded.
Filtered-out marks alone produce an error. Native filename bytes remain intact.
Expansion is bounded to 2,048 arguments/64 KiB per command and 256 KiB per action.
`{other_selected}` uses the same rules for the opposite pane.
`{selected_list}` and `{other_selected_list}` provide a path to a temporary,
newline-delimited file list. Lists use native filename bytes, reject names with
CR/LF, and contain at most 2,048 paths/256 KiB. They are created in private
directories only after Run and removed after completion or failure.

An action can declare up to eight parameter prompts before its command lines:

```text
>1 ~S~earch selected files
? query "Text to find" "TODO"
grep -n -- '{param:query}' '{selected}'
```

Each `? name "Label" "default"` declares a field; the default is optional.
`{param:name}` occupies one whole argument, including spaces or Unicode.
Parameters and pane context are captured for the action; editing a parameter
never evaluates shell syntax. Enter/Review opens the existing command review;
Run remains a separate step. Esc from parameters cancels without execution or
temporary-file creation. Nested Help preserves the draft and focus.

Every action shows its working directory, panel context, executable and arguments
before Run. Commands run sequentially in the active directory, stopping on failure.
DN restores the normal terminal for interactive programs, then waits for Enter
before returning and refreshing the panels. On macOS/Linux, Ctrl+C interrupts the
command and returns to that prompt. Windows command interruption is unverified.

There is no implicit shell or DOS batch expansion. For pipelines/built-ins/scripts,
invoke a shell explicitly, e.g. `/bin/sh -c 'printf "%s\n" "$DN_FILE"'`.
`DN_FILE`, `DN_DIR`, `DN_OTHER_FILE` and `DN_OTHER_DIR` are native environment
values; quote their expansions. Windows has a small `cmd` starter menu. Original
DOS `!`, `$`, `%1`…`%9` and batch flags are not translated; use the native
parameter and selection placeholders above instead.


ZIP, TAR, TAR.GZ and TGZ archives open directly in the active file pane with
Enter, double-click or File → Browse archive. Each pane navigates independently;
the header shows the archive and its internal directory. Sorting, filename filters,
quick search and normal marking controls work inside archives. Enter opens folders
or previews regular members; F3 opens the bounded read-only text/hex viewer.
Closing the viewer returns to the same pane. Backspace and `..` go up; at the archive
root they return to disk and highlight the archive. Ctrl+PgUp returns to disk from
any depth. The outer cursor, marks, filter and scroll position are restored against
a refreshed directory listing. Esc cancels indexing or preview work; Ctrl+R rereads
the archive. F1 explains archive-pane controls.

F5 extracts marked items, or the current item when there are no marks, through the
shared Copy dialog and Transfer Center. Folders include descendants and empty
subdirectories. Paths are relative to the current archive directory: `a.txt` inside
`docs` extracts as `a.txt`; selecting `docs` at the root includes `docs/a.txt`.
The other disk pane supplies the default destination. When both panes show archives,
enter an explicit absolute disk path or use Tree/history. Copy to Temp Drive works
through the same extraction path. Accepted jobs continue after leaving the archive.
Refuse stops on existing top-level destinations; Skip leaves each existing file or
folder untouched, without merging directories. Preview and Cancel never extract.

**File → Create archive…** packs marked disk files and folders, or the current
item, into a new ZIP. The compact dialog asks for the archive path and an optional
password with confirmation. The default path is in the other disk pane, or the
active disk pane when the other pane shows an archive. Compression is normal
Deflate. Folder names, hidden descendants and empty directories are preserved;
originals remain untouched. Links and special files are rejected. ZIP names must
be portable Unicode, with no conflicting case-folded names. The destination must
be outside selected folders and must not already exist. Creation runs through
Transfer Center, continues while navigating, and supports cancellation. Only a
complete ZIP is published; cancelled or failed staging is cleaned up. Limits are
100,000 entries, 64 GiB of source file data and the existing browser metadata limits.
ZIP updates are described below. Removing originals, split volumes and TAR creation are unavailable.

A blank password creates an ordinary ZIP; a nonempty password encrypts file
contents with AES-256. Filenames remain visible. AES ZIP requires a compatible
application (for example 7-Zip); support varies in operating-system archive tools.
DN can list encrypted ZIPs without a password. Preview and F5 extraction ask for
one when needed; a wrong password allows retry and Cancel leaves files unchanged.
Credentials are remembered only for that archive pane until close or refresh;
accepted extraction jobs retain their own in-memory credentials until finished.
Nothing stores passwords in configuration, destination history or diagnostics.
Encrypted contents are authenticated before preview text or extracted files are
published. Password checking is cancellable and limited to 64 GiB per selection.
The viewer still retains only its bounded preview, even when authentication reads
an entire encrypted member. Both AES ZIP and legacy ZipCrypto reads are supported;
new archives always use AES. No external archiver is required on any platform.

TAR/TGZ, RAR and 7z remain read-only. ZIP supports the updates described below.
Moving members, mkdir, source removal, links/special-file extraction and nested
archive browsing remain unsupported. Extract members before running native commands. Unsupported or unsafe selected trees and incomplete catalogs are
rejected before extraction. Portable output names exclude Windows device names,
case-folding collisions and names invalid on Windows. No archive ownership or
privileged permission bits are restored. Available times and ordinary permissions
are retained. Files are streamed into private staging on the destination volume;
checksums and source identity are checked before guarded publication with confirmed replacement.
Cancellation removes owned staging; already published items remain if a later
publication fails. Previewed members stay in memory and do not enter file history.

Limits are 64 GiB per source; 100,000 members; 200,000 virtual nodes;
64 MiB tree metadata; 64 path levels/4 KiB paths. TAR traversal/decompression and
ZIP creation input are bounded to 64 GiB. ZIP indexing validates ZIP32/ZIP64
central-directory offsets, counts and metadata before library indexing. Indexing
and ZIP/TAR preview reads have 60-second budgets; extraction has a one-hour read
budget. Archive previews stay bounded to 64 MiB/1,000,000 lines. ZIP supports
Stored and Deflate; multi-volume/self-extracting layouts and duplicate names are
refused. RAR and 7z use internal Rust decoders; encrypted headers can ask for a
password before listing. RAR multi-volume sets are refused. 7z header sizes and
unpacked totals are checked, and decoder dictionaries/models use a 256 MiB limit
per structure. These limits do not guarantee a fixed total process memory bound
inside third-party parsers. Solid archives may need earlier entries decoded to
reach a selected member. Cancellation remains available.

## ZIP member updates

Open a ZIP in one pane, select disk files/folders in the other and press F5.
**Update ZIP** captures those sources and the ZIP's current internal directory.
Click Update (or choose it with Tab/Shift+Tab and Enter) to explicitly approve
replacement of matching files. Existing folders merge inside the archive;
unrelated members remain unchanged. Cancel is initially selected. Ordinary F5
extraction and Copy to Temp Drive keep their existing filesystem destinations
and conflict rules. Copying disk files with a non-ZIP archive in the other pane
still asks for an explicit filesystem destination.

F8 inside a ZIP opens a separate confirmation for permanent member removal,
including selected folder descendants. Cancel is initially selected; system Trash
does not apply to entries inside ZIP files. The ZIP container remains.

F4 opens a regular ZIP text member (up to the editor limit) in a private working
copy. It uses the ordinary encoding chooser, editing, undo and dirty-close guards.
F2 writes back through a complete staged ZIP rebuild; Save As exports a regular
file. Failed archive saves retain dirty text and allow retry. The archive's source
identity is checked before publication; external changes require reopening or
exporting the draft with Save As. Unrelated compressed members and archive
comments are retained, including encrypted members. Additions to encrypted ZIPs
require the correct password and use AES-256. Archive passwords never enter
configuration or recovery. Recovery of an archive editor is an untitled text
snapshot, so it cannot silently overwrite an archive on recovery. Private working
copies and recovery snapshots contain plaintext member content. Archive editors
retain their own in-memory password until closed; refreshing a pane can forget
its password independently. Closing removes owned editor working copies through
the normal cleanup path.

Updates run in Transfer Center; editor saves use the existing owned editor worker.
Both stage beside the archive, recheck source/destination identities and publish
only completed output. Failed/cancelled work removes owned staging and retains
the old ZIP. A post-publication durability warning is reported separately. Other
panes showing the changed ZIP refresh after completion. Updates require enough
free space for the replacement archive; they do not modify a ZIP in place.


Menu scope: ≡, File, Utilities, Panel, Manager and Options. Directory tree lives
under Manager; Tab/Shift+Tab switch panels. Historical aliases such as Panel Setup and
Options → File Manager → Setup remain. The editor keeps its original headings;
Block (Alt+B) offers selection, cut, copy and paste. Unassigned editor function
keys have no action labels or mouse targets. Paragraph alone remains
intentionally dimmed, with no dropdown. Editor preferences remain under Options.
Confirmation policy explains safeguards; it does not offer switches to disable
them. Save/Load desktop continues to persist colors and settings.

Unsupported commands are not menu placeholders. Disk administration/recovery,
DOS communications/country/printer setup and built-in printing are outside this
app's scope. Save all remains outside this pass; desktop movement and zoom use
the shared window controls described below. Future work includes permission editing
and additional archive formats.
Split/combine and line drawing remain low priority. No settings format changes.

**Ctrl+O** in the Classic profile reveals the terminal's real primary screen and
scrollback. In the Mac profile, press **Ctrl+O twice**; **Alt+F5** and
**Manager → Terminal output** also reveal it. **Ctrl+O, Esc or Enter** returns to DN.
Use your terminal's own scrolling, text selection and copy controls while output
is visible. The view is read-only: typing, paste and clicks do not execute commands
or edit the saved command draft. It starts no shell and does not replay output.
Background work continues; dialogs and editors keep their state, and resize causes
a full redraw on return. Blocking dialogs must be closed before revealing output.

Output includes commands run from DN and earlier shell scrollback. Programs using
their own alternate screen control what they leave in the primary terminal.
After a DN command finishes, Enter, Esc or Ctrl+O returns immediately to the panes.

The bottom row is a command prompt with a blinking cursor, not a status line.
Type a single-line command and press Enter to run it in the active directory,
using `$SHELL -c` (or `%COMSPEC% /D /S /C` on Windows). Commands run with your
normal permissions in the real terminal, without file-operation safeguards.
After completion, output stays visible until Ctrl+O, Esc or Enter. Background
polling continues; returning restores the panes, with listings refreshed.
An empty Enter still opens the highlighted entry. Esc clears the command;
Left/Right/Home/End, Backspace and Delete edit it when nonempty. Up/Down still
navigate files. Ctrl+E/Ctrl+X recall previous/next submitted commands (100 unique,
session-only); Shift+Insert pastes system text with an internal clipboard fallback. Bracketed paste never
executes commands, and multiline/control-character input is rejected.
Space/+/-/* retain selection actions when the prompt is empty. `cd`, `cd ~` and
`cd "directory with spaces"` navigate the active panel; other shell commands use
a child process, so environment changes do not persist. Long paths and commands
scroll/clip to keep the insertion cursor visible. Command history saving is optional and off by default; see [command history](#command-history-and-copying-names).

## Language and regional formats

Options → Configuration → Language / date & time offers English and Russian.
Use Up/Down or Tab to choose a row; Left/Right or Space cycles its value. Clicking
a row also cycles it. Enter/OK applies the draft; Esc/Cancel discards it. The
preview shows the chosen format before applying. Language and formats are independent.
English menu shortcuts still work alongside Russian mnemonics.

Choose YMD/DMY/MDY, date separators `-`, `.` or `/`, 12/24-hour time and time
separators `:` or `.`. Footer dates use a compact two-digit year; column dates
use four digits. File information keeps the timezone offset. Archive dates retain
their original timezone meaning. Machine timestamps, filenames, commands and file
contents are unaffected. The 12-hour clock reserves extra header space for AM/PM.

Preferences persist through the usual settings store and Save/Load desktop:
`language=en|ru`, `date_order=ymd|dmy|mdy`, `date_separator`, `time_format=24|12`,
and `time_separator`. Older configurations retain English/ISO date/24-hour defaults.
Unknown language/format values use safe defaults.

UTF-8 catalogs in `locales/en.lang` and `locales/ru.lang` are compiled into the
binary. Each record is an English message ID, a tab, and its translation.
Backslash/newline/tab use `\\`, `\n`, `\t` escapes; `~` marks a mnemonic.
Keep corresponding IDs and unique menu mnemonics when editing translations, then
rebuild. Catalogs are not loaded from the current directory. Missing resources
fall back to English; some detailed diagnostics remain English and OS errors are
shown unchanged. No system locale or timezone settings are changed.

## Filename filter and file types

Panel → Filename filter… (Alt+Del) starts in the current filter mode. **Wildcard**
keeps case-sensitive `*`/`?` matching; semicolons are literal, not separators.
Empty input or `*` clears the wildcard filter. **File types** lists extensions and
counts from the loaded panel cache, including entries excluded by the filename
filter. Hidden entries follow the panel’s hidden-file setting; no new read or
recursive scan is started.

Use Space/click to select several types and choose **Show selected / Hide
selected**. Arrows, Home/End, Page keys and wheel navigate. Matching is exact and
case-sensitive on every platform: `.jpg` and `.JPG` are separate. Only the final
extension counts (`archive.tar.gz` is `.gz`). **No extension** includes `.profile`;
a trailing dot is a distinct empty extension, displayed as `.`. Directories and
`..` stay visible in File types mode; wildcard behavior is unchanged.

Apply commits to the originating pane; Cancel/Esc discards all draft edits.
Clear resets the draft; Apply without selected types clears filtering. Marks
remain, including filtered-out marks; file operations use visible marks. The
highlighted native filename is retained when visible, otherwise selection and
scroll are clamped. The other pane stays unchanged. Reopen the dialog if its
captured directory changes before Apply. F1 opens filter help.

The picker shows at most 256 distinct types, retaining active selections even
when their current count is zero. A notice explains a limited list; use Wildcard
for other extensions. The serialized native selection is limited to 4 KiB;
oversized choices are refused without changing the live filter. Refresh retains
filters; archive/remote exit restores the originating pane’s filter. Panel session
restoration also preserves the selected mode and native extension keys.

## Comparison report filters and refresh

**Show** selects All, Different, Left only, Right only, Identical or Not compared.
Navigation and Open left/right always use visible results; filtered counts are
shown separately from whole-snapshot totals. **Refresh** rescans the captured roots,
not newly navigated panel directories. It is disabled while scanning. Previous
results remain visible and labelled stale until completion or cancellation supplies
a new complete or explicitly partial snapshot. Selection and scroll anchors follow
relative native paths where possible. Stop/Esc cancels scanning first; the next Esc
closes the report. Filters last only for that report. F1 opens help. No file contents
or pane marks are changed.

## Command history and copying names

Utilities → Commands History (Alt+F8) lists the current session’s commands, most
recent first, with up to 100 unique entries. Type or paste a filter to match any
part of a command, ignoring case. Arrows, Home/End and page keys select entries;
Tab moves between the filter, list and buttons. Enter/Use or double-click puts
the exact command back in the prompt for editing. It never runs automatically.
Esc/Cancel keeps the previous prompt and cursor. Ctrl+E/Ctrl+X recall still works.
System Setup → **Save command history** defaults off. Enabling saves only new
accepted submissions, not earlier session commands, as plain text in
`command-history.toml` beside the actual configuration. The file is versioned,
limited to 100 commands / 1 MiB; oldest commands are trimmed. Each command remains
limited to 16 KiB. Saving runs in background independently of Save settings on exit;
the preference itself follows normal configuration saving. Stored history loads
without replacing the current prompt or executing anything. Disabling keeps the
stored file. **Clear history…** asks for confirmation (Cancel by default), clears
session and stored commands, and keeps the current prompt. Corrupt or inaccessible
storage retains session history and shows a nonblocking notice. Concurrent DN
instances merge new submissions under a lock; another instance's recalled cache
is never written back as a snapshot. F1 explains these controls.

File → Copy names / paths → Names / Full paths copies visible marked entries,
or the highlighted entry if no marks exist. The order matches the panel listing.
Multiple entries are separated by newlines, without a final newline or shell
quoting. Parent `..` is excluded; marks hidden by filtering do not cause fallback
to the highlighted entry. Invalid Unicode, embedded CR/LF and text over 2 MiB
are rejected without changing the clipboard.

Copy also updates the system text clipboard when desktop access is available.
Editor Copy/Cut and Paste exchange text with other applications; Shift+Insert in
the command prompt reads the system clipboard too. The internal clipboard remains
the fallback when desktop access fails or DN runs in a Linux virtual console.
An empty system text clipboard pastes nothing. Invalid text or text over 2 MiB
is refused. Clipboard reads run in the background; changing the destination window,
text or cursor before completion discards the pending paste. Bracketed terminal
paste continues to work. Linux uses X11 or Wayland data-control when supported by
the compositor; clipboard persistence after DN exits depends on a clipboard manager.
SSH uses only a desktop clipboard accessible to the remote process; no OSC 52
sequence is sent. Set `DN_DISABLE_SYSTEM_CLIPBOARD=1` before launching DN to use
only the internal clipboard.
DN's internal clipboard is session-only. Shift+Insert pastes into the command prompt
only when its existing single-line validation permits the text. Copying paths
does not insert or execute a command.

## Classic panel footer

Below the listing, each panel shows the highlighted entry in cyan, a centered
yellow selection summary with white numbers, then a gray volume-space line with
white figures. With no marks it reads “No files selected”; marked files show
their cached byte total and count. Selected folders are counted separately and
never sized recursively. Unknown file lengths show `+ ?`. Only visible marks
contribute; the filter separator continues to report hidden marks. Quick search
temporarily uses the selection row.

The last line shows space available to the current user and total capacity for
the filesystem containing that panel’s directory. Exact byte counts are used
when they fit, otherwise rounded binary units (KiB/MiB/GiB/TiB) are shown. This
is volume capacity, not the size of the directory. On APFS it may represent a
shared container; operating-system storage tools can account for purgeable space
differently. Snapshots refresh in the background about every five seconds, on
directory changes and after Refresh. Rendering and clock ticks perform no volume
queries or directory scans. Failed queries display “Volume space unavailable”.
On Windows only, each panel’s bottom border contains assigned drive letters,
with the current drive highlighted. Click a letter to open its root, or click
`*` for the full drive picker. Alt+F1 selects a drive for the left panel and
Alt+F2 for the right; choose with the arrows/Tab and Enter, or type a letter.
Escape cancels. Assigned letters refresh about every two seconds; disconnected
or unready drives report a directory error and leave the previous folder open.
UNC paths remain supported and do not highlight a drive letter. This strip and
these shortcuts are absent on macOS and Linux.

## SmartPad

**Utilities → SmartPad** or **Alt+Q** opens a floating scratch editor on every
platform. In the Mac-friendly profile, **Ctrl+O**, release, then **;** is an
alternative. Existing Ctrl+O then Q quick-view behavior is unchanged.

There is one SmartPad per session. Calling it again reuses the same document,
including text, undo history and cursor position. Alt+Q from SmartPad returns to
the document that called it; if that document has closed, it returns to the file
manager. Switching away retains unsaved notes without a confirmation.

SmartPad uses the normal editor: Unicode, search, undo, F2 / Ctrl+S save, Save As,
window movement/zoom and the Open windows list. It starts with a plain empty
buffer and uses the active panel directory as the initial Save As location.
No destination file is created until you save. Save As retains the SmartPad identity and
normal confirmation and conflict checks. Closing or quitting protects unsaved notes through
the existing save/discard/cancel guard. Closing the document ends that scratchpad;
the next invocation creates a new empty one.

Existing editor crash recovery also checkpoints hidden SmartPad drafts. Recovered
notes open as ordinary editor documents. There is no separate notes file,
automatic startup restore or new configuration preference. Blocking dialogs,
file pickers, confirmations and exit review retain focus and prevent invocation.

## Music Player

Enable **Music Player** in **Options → Configuration → Plugins** first; it is
experimental and disabled by default. Audio playback is supported on macOS, Linux and Windows when the build includes
the default `audio` feature. Linux uses the configured ALSA default device,
Windows uses WASAPI and macOS uses CoreAudio; Linux tty needs no graphical
session, but your user must have access to the output. Devices are opened only
when playing. Missing devices, access failures and disconnections stop playback
and leave the error visible; Play retries without launching an external app.
Builds made with `--no-default-features` show an unavailable notice, disable
import/playback and preserve normal external opening.

Supported files: **MP3**, native **FLAC**, **WAV/WAVE** (PCM or floating-point),
and **Ogg Vorbis** (`.ogg` / `.oga`). Headers identify the actual media format;
extensions determine which files Enter and folder imports consider. Opus,
AAC/M4A, Ogg FLAC, and chained/multiplexed Ogg streams are outside this support.
**CUE sheets** (`.cue`, case-insensitive) import named tracks from the supported
local audio formats. Enter/double-click opens a CUE sheet when the plugin is enabled,
even when automatic opening of ordinary music files is off. **Open…** starts its
first track; **Add…** and panel imports append without interrupting playback.
Track selection, seeking, shuffle/repeat and automatic endings use `INDEX 01`
boundaries, including sheets referencing multiple files. Referenced audio is not
also imported as a whole-file track during the same folder scan. CUE text must be
UTF-8 (optional BOM) or UTF-16 with BOM; filenames are relative to the sheet.
Disc images, unsupported audio formats and synthetic pregap silence are not supported.
Malformed sheets or missing audio are reported without adding half a sheet;
the existing 64-track queue limit can truncate an otherwise valid import, with a notice.
CUE input is bounded to 1 MiB and 256 parsed tracks. No legacy encoding is guessed.

The player starts **compact**, and opening music preserves the selected view.
Use **Alt+Z** or the title-bar zoom control to expand; playback errors may expand
the player to keep diagnostics visible.

No FFmpeg or external codec installation is needed. Utilities → Music Player
uses the new menu mnemonic S; the old Alt+U, 3 sequence remains an alias.
The saved plugin ID and settings section stay `mp3_player`, so existing enable,
opening, volume and seek preferences continue to work.


On any supported audio build, enable **Play music files in internal player** directly below the plugin
checkbox to use Enter/double-click for internal playback. It is off by default
and unavailable while the plugin is disabled. It overrides custom associations for supported music files;
Ctrl+Enter still opens the OS default app. Only the current regular supported music file is
used, regardless of marks. The player retains its queue, reuses an entry with the
same native path, and starts it immediately. New files are imported first without
interrupting current audio. A busy import/full queue reports a message. Archive
members and symbolic links keep their existing opening behavior.

Mark music files or folders in a file panel and choose **Utilities → Add music to player**.
Without marks, the command uses the file under the cursor. Files are appended in
panel order; extension matching is case-insensitive. Folders are scanned recursively in name order;
symbolic links and other extensions are skipped. A progress page offers Cancel,
which discards the whole batch without changing the queue. Imports also cancel
when the player closes. Music and background tasks keep running during scanning.
**Open…** uses DN’s file picker to add and immediately play one supported file,
reusing an existing queue entry. **Playlist… → Add…** uses the same picker but
only appends; it does not interrupt playback. Cancelling either picker leaves
the queue and playback intact. Panel imports do not start playback. The queue allows
64 entries, including duplicates. Scanning stops at the queue capacity, 10,000
directory entries or 64 directory levels, and reports limits/unreadable entries.
Valid files from a partial scan are added together on completion.

**Play/Pause** starts, pauses or resumes the current track;
**Stop** resets its position. The outer arrows select the previous/next track
without wrapping by default; the inner arrows use the saved seek step (initially five seconds). Changing tracks while
playing continues playback; otherwise it selects the track without starting it.
Inline **− / +** changes session volume immediately in 10-point steps within 0–100%; the adjacent meter and percentage show its value. By default, tracks play in order and stop after the last.
A file/device error stops playback and appears in the expanded window; the queue
is retained. There are no global media keys.

The **Shuffle** checkbox toggles immediately. **Repeat** opens an owned Off/One/All selector; Enter or a row click applies, while Esc cancels. Repeat Off stops at the end; Repeat One restarts the current track when it
ends; Repeat All loops the queue. Manual Previous/Next bypass Repeat One and wrap
only with Repeat All. Shuffle keeps the visible queue unchanged, visits each entry
once and lets Previous retrace the same order. Repeat All repeats that shuffled
cycle. Changing the queue or toggling Shuffle rebuilds the cycle starting with the
current track. Mode settings reset when the player reopens.

Artist/title from ID3, Vorbis comments (FLAC/Ogg), or RIFF INFO/ID3 (WAV) replace filenames in the queue and player when available.
**Info** shows title, artist, album and the native file path. Tags are read in the
background without modifying source files. ID3v1 and ID3v2.2/2.3/2.4 are supported,
including UTF-8 and UTF-16 text. Missing, malformed, unsupported or oversized tags
fall back to filenames; missing individual fields may fall back to ID3v1.

**Settings…** edits the seek step (1/5/10/30 seconds) and default volume (0–100%).
OK applies both, including the current volume; Cancel/Esc discards edits. The
inline volume controls change only session volume. The focusable elapsed/remaining control toggles elapsed
and remaining track time; remaining has a minus sign and unknown duration shows `--:--`.

FLAC duration comes from STREAMINFO sample counts, WAV from frame counts, and
Ogg from the final granule position after validating page boundaries and CRCs.
Text metadata is bounded; artwork is skipped and source files are never modified.

**Playlist…** opens the live queue with numbered descriptions and track durations.
Enter or Play starts the highlighted track. Add… opens the file picker without
interrupting playback. Remove applies immediately; removing the playing track
stops it. Close/Esc keeps changes and returns to the player. Duration is read in
the background without an audio device; unknown values show `--:--`, and long
durations retain all minute digits. There is no disabled Save button and playlists
are not saved to disk.

Music continues while other windows or dialogs are active. Closing the player,
disabling the plugin or quitting DN stops playback. Reopening starts an empty
queue with the saved default volume and elapsed timing. The internal-opening
checkbox, seek step and default volume follow normal DN configuration saving
(including Save desktop and save-on-exit); playlist and playback modes are not saved.

The expanded **66×18** layout shows artist and title separately, followed by
track/queue count, status and a single elapsed/remaining timer. Long metadata
truncates at whole graphemes; Info keeps full details. A display-only cyan bar
shows elapsed position regardless of timing mode, clamps to duration, and stays
empty when duration is unknown. The volume meter is also display-only. Transport
controls share one row; Open/Playlist and Info/Settings sit in the footer. Errors
and loading notices have a dedicated row. The compact **36×9** counter is unchanged.

Use Alt+Z, the title zoom button, a title double-click or Alt+0 → Zoom to switch
between compact and expanded views. Tab/Shift+Tab choose enabled controls,
Enter/Space activate them, F1 opens help and Esc closes the current page/player.
Ctrl+F5 or title dragging moves it. Tile/Cascade retain the fixed window sizes.
Opening an existing player activates its single window.

## Tetris / Pentix and high scores

The board automatically uses larger, proportionally scaled blocks in larger
terminals (2× from 80×44, 3× from 104×63 and 4× from 128×82). Resizing back
restores the compact board; 80×25 retains the classic layout.

The game uses a classic DN-style board with Info, Next and Best panels and
New / Setup / Top 10 / Pause buttons. Tab/Shift+Tab cycle through the board and
these buttons; Enter activates the selected button. Gravity pauses while button
focus is active. Esc returns button focus to the board; from the board Esc returns
to files. Clicking the board also restores play focus. Top 10 shows Name, Start, End and Score with dotted leaders; the highlighted
entry's line count remains below the table. Pending scores keep a Retry save
button; Tab/Shift+Tab choose Retry save or OK, and Enter activates that choice.
Esc, OK or the title close control returns to the game.

Setup provides ten named levels (1–9 and 0 for level 10), a Classic Tetris /
Pentix radio group and Piece preview. Tab/Shift+Tab visit Level → Game style →
Preview → OK → Cancel. Arrows select within the focused radio group; Space toggles
the style or preview. Enter activates the focused button, otherwise the default
OK; Esc cancels. Setup initially shows the current level. OK starts a new game and
saves these choices; Cancel preserves the existing game and preferences.

Classic uses seven four-cell figures. Pentix uses all 27 original DN figures,
from one to five cells, with its own Top Ten. Both retain the 12×19 well, original
rotation bounds, timing and scoring. Down/Space drops to the bottom and restarts
the gravity timer: the next tick locks the piece. Horizontal adjustment and valid
rotation remain possible until then. No wall kicks, seven-bag or all-clear bonus
are added. The Next well is black and supports five-cell pieces.

Alt+F9 opens the game. Game over shows a compact score message. Enter/OK asks for
a name only when the score qualifies for the active mode's Top Ten; otherwise it
returns to the completed board. Esc dismisses game-over without submitting.
Type or paste a Unicode name (up to 30 graphemes / 240 UTF-8 bytes). Tab/Shift+Tab
visit Input → OK → Cancel → Help → Skip name. Enter activates the selected button;
from the input it saves. Cancel/Esc returns to game-over without recording the
score. Skip name explicitly records Anonymous; blank names also use Anonymous.
Accepted results open the active mode's Top Ten with the new entry highlighted.
F1/Help preserves its parent page, draft and focus, including the selected Setup
mode. F4 shows Top Ten during play. Closing an unfinished game adds no result.

`tetris.conf` beside `config.conf` stores the two leaderboards, last player name
and game preferences, independently of preference auto-save. Versions 1 and 2
remain readable as Classic Tetris. Writes use version 3: existing `score` rows
remain Classic; `pentix_score` rows use the same points,lines,start,end,name
fields. Each table holds at most ten entries. `mode=tetris|pentix`,
`start_level=1..10` and `preview=true|false` remember Setup. Defaults are Classic,
level 1 and preview on. Imported line counts use `-`; `dn_tet_encoding` remembers
the import encoding. Names may contain commas; control characters are rejected.
Older builds that do not support v3 refuse this format rather than rewriting it.

Accepted scores save immediately, even if preference auto-save is disabled.
Writes use a private staging file and lock, merging the latest disk scores before
keeping the top ten; equal scores retain existing order. Read-only, malformed,
unsupported and symlinked files are not silently replaced. A failure leaves the
score or settings draft in memory and shows an error with Retry save in Top Ten.
The play window points to F4 when a write is pending. Unsaved results remain available
when closing/reopening the game during the session; retry after fixing the error.
An explicitly abandoned name prompt or exiting the app before acceptance does not
commit that result.

To import original scores, copy `dn.tet` or `DN.TET` beside `config.conf`, then
open/reopen Tetris. The original countdown-XOR binary format is read directly:
20 short-string/level/signed-score records: ten Classic and ten Pentix slots
merge into their respective tables. Packed 740-byte and word-aligned
760-byte tables are supported. The source file is never written, renamed or deleted.
If both filenames exist on a case-sensitive filesystem, lowercase takes priority.

Imported scores merge with the existing top ten, preserving ties and duplicate
slots while avoiding repeated imports on subsequent opens. The modern file is
saved through its normal lock/staging mechanism, independently of preference
auto-save. Corrupt original files report an error; existing modern scores remain
visible. An invalid modern score file is never replaced by an import.

The original has no encoding label or line count. Choose the correct interface
language before the first import: English uses DOS CP437; Russian uses CP866.
The encoding choice is then remembered in `tetris.conf`, so changing the interface
language cannot create duplicate entries. Original line counts display “—”.
New scores still support Unicode names, full line counts and modern integer limits.


## Grouped settings and DOS preference import

`config.conf` is UTF-8 TOML, with `config_version = 2` at the root. Sections are
`application`, `interface`, `file_manager`, `panels.left`, `panels.right`, `editor`,
`regional`, `screensaver` and `bookmarks`. For example:

```toml
config_version = 2

[application]
save_on_exit = true
shortcuts = "classic_dn"

[interface]
palette = "classic"
show_clock = true

[panels.left]
layout = "brief"
sort = "name"
columns = "name"

[editor]
auto_indent = true
syntax = true
expand_tabs = true
tab_size = 8

[regional]
language = "en"
date_order = "ymd"
date_separator = "-"
time_format = 24
time_separator = ":"

[screensaver]
minutes = 10
selected = ["star_flight"]
```

Omitted fields use current defaults. Known fields require the right TOML type
and a supported value; invalid settings trigger recovery of the whole file rather
than partial application. Unknown TOML values are kept on save, although formatting/comments may
be regenerated. Bookmark slots `1` through `9` retain the existing lossless native
path encoding; set them through Quick directories rather than typing DOS paths.
Settings and other configuration filenames/locations have not changed.

Only TOML with `config_version = 2` is supported. Invalid, oversized, older flat, empty,
unversioned or unsupported-version configurations are renamed to `_old_config.conf`
and defaults load. Existing recovery files are never overwritten: collisions use
`_old_1_config.conf`, `_old_2_config.conf`, and so on. Recovery uses the settings
lock; read-only files, symlinks, inaccessible files or failed renames report errors
and are not discarded. Recovery does not reopen the first-run welcome. There is no
format migration or `config.txt` fallback. Missing files use defaults;
Save desktop or normal saving on exit creates a new TOML configuration.
Locks, external-edit checks, read-only/symlink protections and the 1 MiB bound
continue to apply. Load desktop reloads the file; it does not import DOS settings.

Choose **Options → Import DOS settings…**, enter the original `DN.CFG` path, then
review **current → imported** values and skipped records. The reader runs in the
background; close/cancel discards pending replies. Arrows, PageUp/PageDown,
Home/End and the wheel scroll the preview; Left/Right pan long lines. Tab chooses
Apply or Cancel. The title close control also cancels. Apply is unavailable for
invalid files or when there are no changes.

Supported imports are clock visibility, hidden-file visibility, Name/Extension/
Size/Date sorting for both panels, file highlighting, selection markers, Space
marking, Delete-key handling, editor auto-indent, tab width 1–16 and screensaver
delay. Original delay selectors 0/1/2/3/4 map to disabled/1/2/5/10 minutes.
Unfamiliar record layouts, unsupported modes and invalid tab widths are reported
as skipped. Truncated data, duplicate supported blocks, invalid termination and
unsupported signatures are rejected. Input is limited to 1 MiB and must be a
regular file, not a symlink.

Apply changes supported preferences in memory. Save desktop or normal saving on
exit persists them. The original DOS file is never written, renamed or deleted.
Trash mode, confirmations, shortcuts, language/date formatting, palette and other
preferences stay as they were. DOS drive paths, `.DSK` windows, hardware options,
commands, macros and custom palette files are not imported. User menus,
associations and Tetris score files retain their separate formats. Support is
currently verified against fixtures derived from the original format; real-world
`DN.CFG` compatibility remains provisional until tested with a supplied file.

## Opening and saving from the editor

The editor's **Open** and **Save As** commands use Turbo Vision's file dialog.
**Save** also opens this dialog for an untitled document. Type an absolute or
relative path in **Name**, or browse the **Files** list. Enter on a directory
opens it; `..` moves to its parent. A wildcard such as `*.txt` filters the list.
The **Show hidden** checkbox controls hidden entries for this dialog.

Tab and Shift+Tab move between the native controls. Arrows and PageUp/PageDown
navigate the list; Enter activates the selected item or button. Esc or Cancel
closes the dialog. F1 opens editor help and returns to the same dialog when
dismissed. Keyboard mnemonics and mouse controls are available in both languages.
Unicode filenames and pasted paths are supported.

Open keeps the current document and activates a separate editor, or reuses the
editor already holding that file. Save As asks before replacing an existing
regular file, with Cancel selected initially. Links, directories and destinations
owned or reserved by another editor are refused. An error leaves the document's
changes intact.

## Switching open windows

**Manager → Windows…** or **Alt+0** opens the window list from the file panels,
editor or viewer. The editor also has **File → Windows…**. In the Mac-friendly
profile, press **Ctrl+O**, release, then **U**.

Choose a row with the arrows, Home/End or PageUp/PageDown, then Enter or Switch.
A double-click also switches; Esc, Cancel or the title close control leaves the
current window active. A `*` marks an editor with unsaved changes.

Switching keeps every editor and viewer open, including its cursor, scroll
position, search and undo history. Panel paths, marks, filters and the command
draft remain in place. F4 opens the highlighted file; opening a different file
from the editor's Open dialog creates another document. Reopening the same file
activates its existing editor or viewer. Explicit text/hex viewer requests reload
that viewer in the requested mode.

The manager appears first, followed by documents in creation order. New untitled
editors have distinct numbered labels. Closing a document affects only that
window and uses the normal unsaved-change guard. Save As cannot claim a file
already open or being saved in another editor.

Exiting reviews all unsaved editors, starting with the most recently used.
Cancel keeps all documents, including buffers already approved for discard;
completed saves remain saved. Buffers also survive a settings-save failure.
Dialogs block switching until closed, and nested help returns to its parent.

Editors, viewers and the single game window share a floating desktop over the
fixed file panels. Editors and viewers open maximized. Drag their title to restore
and move them; drag the bottom-right corner to resize. Double-click the title,
click its zoom control, or press **Alt+Z** to maximize or restore. The window list
also offers **Size/Move** and **Zoom** when the selected window supports them.

**Ctrl+F5** starts Size/Move for the active document or top dialog. Arrows move one
cell; Shift+arrows resize supported windows; Ctrl+Left/Right move eight columns.
Home/End align left/right, PgUp/PgDn align top/bottom, and Tab/Shift+Tab move
horizontally. Enter accepts; Esc restores the starting geometry. While dragging
or using Size/Move, the captured frame and title turn green; releasing the mouse,
accepting or cancelling restores their normal colors. Editing and paste
are suspended during movement. Ctrl+F5 still sorts by date in the file manager.

Clicking an exposed background document raises it; its first client-area click
only activates it. Clicking exposed file panels selects the manager while leaving
floating windows visible. Dialogs block the background, and new children center
over their parent. Help can be resized; ordinary forms and game pages keep their
sizes. Tetris pauses during movement and while another window has focus.

Geometry lasts until a window closes. Terminal resizing clamps windows while
retaining their preferred floating geometry for a later expansion. Open documents
and window positions are not restored after restarting. File panes remain fixed.

**Manager → Tile / Cascade**, also available in **Alt+0 → Open windows**, arrange
all document windows (editors, viewers and Tetris). Tile divides the desktop into a
balanced grid in creation order, adjusting cells for each document's minimum size.
If a balanced grid cannot fit the game alongside other documents, Tile tries a
separate strip for the fixed-size game before refusing the arrangement.
Cascade follows the current stacking order with diagonally offset title bars and
a shared bottom-right corner, like DOS Navigator. Both preserve the active
document, stacking order, edits, undo history and scroll state. Arranged bounds
become each resizable window's restore size for Alt+Z. Tetris participates at its
fixed 54×23 size: Tile places it at its cell's top-left, and Cascade limits its
offset to keep the entire board on screen. Dialogs and file panels are excluded.
Close blocking dialogs or finish Size/Move first. If the documents
cannot fit their minimum sizes, a message appears and every document keeps its
previous geometry. Resize the terminal or close some documents before retrying;
terminal resizing never automatically retiles the desktop.

## Context help

F1 opens help for the current screen or dialog. Press F1 again for Contents.
Tab and Shift+Tab select links; Enter follows the selected link. A single mouse
click selects a link and a double click follows it. Alt+F1 or Backspace returns
to the previous topic with its scroll position. Arrows, PageUp/PageDown and the
mouse wheel scroll. Esc or the title close control returns to the parent dialog
or document. Help blocks document switching until closed.

## Hiding the menu bar

Options → Configuration → Interface → **Hide menu bar** gives the top row to the
file panes. Enter applies the setting; Esc cancels the draft. It is saved with the
other interface preferences. F9, Alt plus a menu letter, or a click on the top edge
reveals the menu temporarily. Esc or choosing a command hides it again without
moving the panes. Uncheck the option to keep the bar visible.

The manager menu is hidden while Tetris is open. The game's buttons use DOS
Navigator's dark faces, yellow shortcut letters and offset black shadows.

Dialog buttons share DOS Navigator's dark faces and black offset shadows.
Yellow captions with cyan inward arrows identify the focused/default action;
disabled buttons have dim captions. In Colors, OK is the Enter default while
browsing or editing attributes. Tab to Cancel or press Esc to restore the previous
color table.

## Related selection and block commands

Panel → Selection → **Select/Unselect same highlight type** matches the first enabled filename
group, falling back to the built-in file categories. Distinct groups stay distinct
when they use the same color. **Select/Unselect same extension** ignores extension
case, excludes directories/links and groups extensionless files together. Both
operate on visible entries and preserve marks outside the current filter.
Ctrl+Plus/Minus selects/unselects the same type; Ctrl+Shift+Plus/Minus uses the
extension, when the terminal reports these modifiers distinctly. Menu actions
are available in every terminal. Ordinary Plus/Minus still open wildcard prompts.

Editor → **Block** provides Indent/Unindent, Uppercase/Lowercase/Capitalize words
and Sort selected lines. Tab indents selected lines; Shift+Tab unindents selected
lines or the current line. With no selection, Tab retains ordinary tab insertion.
Indentation follows the current tab width and Expand tabs setting. Case conversion
supports Unicode, including characters whose converted form changes length.
Sorting uses stable, case-sensitive Unicode order on whole selected lines,
retaining each position's original line ending and the final newline state.
Ambiguous blank-line moves that would fuse separate CR/LF endings are refused
without changing the buffer.
A selection ending at the next line's start excludes that next line. Every change
is a single undoable edit; none saves the file automatically.

Editor → **Misc → Matching bracket** (Ctrl+]) jumps between nested `()`, `[]` and
`{}` pairs at or immediately before the cursor. Supported language lexers exclude
quoted strings/comments, independently of syntax-color visibility. Plain text
matches structurally. Mismatched nesting leaves the cursor unchanged.

Viewer **Ctrl+G / Alt+G** (Mac prefix: Ctrl+O, then G), or its **Go to** function-bar
button, opens an owned navigation dialog. Text mode accepts 1-based line numbers;
Hex mode accepts 0-based decimal byte offsets or `0x` hexadecimal addresses and
highlights the destination byte. Bounded previews accept addresses only within
their loaded contents; streaming disk viewers read the requested window. Invalid input retains the draft and
position. Enter applies, Esc cancels, and Tab/Shift+Tab traverse field/buttons.

## Editor crash recovery and save outcomes

DN checkpoints dirty editors, including untitled and inactive documents, in a
private `editor-recovery` directory beside `config.conf`. It attempts checkpoints
at roughly five-second intervals while the event loop runs; slow I/O and queued
work may delay completion. A checkpoint is also requested before shell handoff.
Recovery restores the **last completed checkpoint**, so edits since that point
may be lost after a crash. It does not automatically save over your source files.

On startup, abandoned sessions offer **Recover / Inspect / Discard / Later**:

- Recover opens a separate, dirty untitled document, retaining the text, encoding and BOM
  preference and checkpoint cursor/selection. Save As requires confirmation
  before replacing an existing regular file. Undo history is not restored.
- Inspect opens a bounded, read-only preview using owned Help, then returns to
  the same recovery dialog and focused button.
- Discard removes that checkpoint. Later/Esc leaves it on disk; use
  **File → Recover unsaved documents…** to return to deferred entries.
- Corrupt or unsupported checkpoints cannot be recovered or inspected. They stay
  on disk until explicitly discarded. Partial staging files are not offered.

If **File → Recover unsaved documents…** finds no waiting checkpoints, it shows
one **No files to recover** dialog. Acknowledging it closes the message. Empty
startup scans do not show this dialog automatically.

Session leases exclude live DN instances and prevent two instances from claiming
one abandoned session concurrently. Checkpoint files are versioned, checksummed,
bounded, synchronized and published by sibling-file replacement. On macOS/Unix,
recovery directories require owner-only access and records use mode 0600;
symlinks, hard-linked records and unsafe directories are refused. Native source
paths are encoded losslessly and are descriptive metadata, never restore targets.

Recovered data remains in its original checkpoint until a replacement checkpoint
is completed, or the document is successfully saved or explicitly discarded.
Dirty buffers and their checkpoints survive cancelled quit reviews and settings
save failures. Final cleanup happens after the existing quit and settings checks;
if cleanup fails, DN retains the remaining data and asks you to acknowledge the
notice before finishing exit. No recovery files are removed merely because the
process terminates or a checkpoint update fails.

Saving now distinguishes three outcomes:

- **Not published:** the attempt did not replace the destination; the buffer stays
  dirty and current file/conflict safeguards still apply.
- **Saved:** file synchronization, publication and directory synchronization
  completed; the editor may mark the revision saved and retire its checkpoint.
- **Written, durability unconfirmed:** publication succeeded but directory
  synchronization failed. DN updates the file identity, retains dirty/recovery
  state and cancels pending close/quit. Save retries confirmation without replacing
  an unchanged published revision. If you edit again, the normal checked save
  path applies. External changes are still checked before retrying.

Atomic replacement and conflict checks do not constitute an atomic compare-and-
replace against an uncooperative external writer. Keep the file size/encoding
limits and external-change safeguards in mind when editing concurrently elsewhere.

## Help window controls

Help windows use the shared desktop **Expand/Restore** title button. The button,
Alt+Z and title double-click use the same window geometry, preserving the current
Help topic, scroll position and back history. Expanded Help stays within the
workspace when the terminal shrinks and restores its remembered floating bounds.
Welcome uses the same Expand/Restore and resize controls, preserving its selected
action and returning to its remembered bounds.

## Temp Drive

`Utilities → Temp Drive` opens DN's persistent storage directory in the active
panel. These are real files, not references to originals. Use F5 from the other
panel, or `File → Copy to Temp Drive…` to open the standard Copy dialog for marked
items (the current item when nothing is marked). Existing files prompt for
replacement by default; Refuse and Skip remain available. The usual queue,
cancellation and copy options apply.

The directory is `temp-drive` beside the actual configuration file: normally
`~/.config/dn/temp-drive` on macOS/Linux (honouring `XDG_CONFIG_HOME`), or
`%APPDATA%\Directory Navigator\temp-drive` on Windows. It is created when first
opened or used for copying. Contents survive restarts even with Save on exit off;
they are never automatically cleared. No system temporary directory is used.

`Utilities → Clear Temp Drive…` asks before clearing **all** contents, including
hidden and filtered files and folders. Cancel is selected initially. The command
uses the ordinary Trash/permanent-delete preference and never deletes the Temp
Drive directory itself. It is unavailable while file operations are pending.
Completed deletions remain completed if cancelled or interrupted; remaining items
are retained. Root or source replacement after confirmation is rejected.

Inside Temp Drive all ordinary panel operations apply. F8 acts on real stored
files, and F6 can move them elsewhere. Parent navigation leaves the directory
normally. A file or link substituted for the Temp Drive root is rejected.

## Markdown viewing and editing

F3 opens decoded `.md` and `.markdown` files (case-insensitively) as formatted
Markdown. F6 switches between Markdown and source; explicit **As Text** starts
with source, and **As Hex** keeps the ordinary hex viewer. Enter associations
and the Quick View pane keep their existing behavior. Archive members, including
password-protected ZIP members, use the same rendering after authentication.

Formatting includes headings, emphasis, strikethrough, quotes, lists, task lists,
rules, inline/fenced code and aligned tables. Prose wraps by default; wide code
and tables retain their layout and use Left/Right horizontal scrolling. F2 toggles
wrapping. F7 searches displayed text, Shift+F7/Ctrl+F7 continue forward/backward,
and Go to uses original source line numbers. Mode switches and resizing preserve
the source anchor. Links show their labels and URLs; images show captions and
paths. HTML is literal text. Nothing loads resources, follows links or runs HTML.

F4 edits the original Markdown source with syntax highlighting, including fenced
code in the editor's existing supported languages. Disabling syntax colors keeps
source text unchanged. **F5** (the `Prevw` button) or **Misc → Markdown preview**
opens a read-only snapshot of the current buffer, including unsaved or untitled
text. F5 returns to its editor; reopening refreshes and reuses that editor's
preview. Esc closes the preview and returns to its live source editor. If the
source editor has closed, normal viewer-close behavior applies. Multiple editors
have independent previews. Cursor, selection, undo, dirty/recovery state, BOM and
line endings remain intact. Previewing creates no temporary file or view-history
path. In the Mac profile, Ctrl+O then 5 previews/returns; Ctrl+O then m toggles
Markdown/source in a viewer. F1 explains the new controls.

Markdown input is bounded to 64 MiB. Rendering is limited to 64 MiB,
500,000 output rows, 64 nested containers and 1,000,000 style spans. Exceeding
a rendering budget falls back to source with a notice.
Malformed Markdown is displayed tolerantly; exceeded limits or renderer failures
show source with a notice. Parsing is cancellable and document-owned; stale
replies cannot replace newer edits or activate an inactive window.

### APK Workshop

Enable **APK Workshop** in Options → Configuration → Plugins (off by default).
Enter/double-click on a regular `.apk` opens this plugin before file associations;
explicit OS opening still bypasses it. Utilities → APK Workshop also opens APKs
or `apk-project.toml` through the native file picker.

The independent DN document has Overview, Files, Manifest, DEX, Changes and Device
pages. F3 previews; Enter enters a folder or previews a member/method; Backspace
returns to a parent. F4 opens an editable project file in DN's editor. F5 extracts
the selected member/folder through Transfer Center. Use Filter to search visible
rows; DEX → String uses finds references in method instructions. DEX inspection
is read-only and shows instruction offsets, code units and resolved string/method
references; it does not reconstruct Java. Unsupported DEX/resource structures are
reported as partial inspection, not silently treated as complete.

Project creates a **new** persistent directory with `source.apk`, `files/` and
`apk-project.toml`. Open the metadata file later to resume. Files dir opens the
working files in the manager: ordinary DN create/delete/edit controls work there.
Refresh updates Changes. Restore discards the selected file's change (or manifest
changes); there is no undo for this explicit restore. Assets and other ordinary
files are editable; DEX, compiled resources, native libraries and signature files
remain protected. Manifest offers debuggable, version code/name and ordinary
uses-permission edits; the readable XML is a preview, not an editable build source.
Resource string/configuration values are shown with the Manifest listing when
supported. The original selected APK is never changed.

Export creates a new **unsigned** APK, removing obsolete signature records while
preserving unrelated META-INF entries. Sign runs SDK zipalign, apksigner and
verification before publishing a new APK. Tools edits SDK paths for the session;
auto-detection uses PATH, Android SDK environment variables/default locations,
and JAVA_HOME/Android Studio's runtime when available. Java is used only for SDK
signing/key generation. No apktool, SDK download or network service is required
for inspection. Test key explicitly creates a new keystore: alias
`androiddebugkey`, password `android` (testing only). A custom keystore and alias
can be used instead; a separate key password is optional (blank reuses the keystore password).
Passwords are not saved in configuration, projects or logs.

Device → Devices explicitly invokes ADB. Select a device with state `device`,
then Install a signed export, Launch the detected launcher activity, Stop or
start/stop Logcat. Multiple devices require a choice; unauthorized/offline devices
cannot be used. Logcat keeps a bounded recent history, supports text filtering,
and Save log writes to a new file. Closing the plugin stops its own processes,
without killing the shared ADB server. DN does not uninstall apps to resolve a
signature mismatch. The first release supports standalone APKs, not split/APK
sets, AAB, Smali rewriting or breakpoint/native debugging.


## Text encodings in F3 and F4

The viewer and editor support UTF-8, UTF-16 LE/BE, CP866, Windows-1251,
KOI8-R and Windows-1252 on every platform. BOM and valid UTF-8 are detected
without statistical guessing. Unknown plausible text opens an owned encoding
chooser with a preview. F3 also offers Hex; binary files default to Hex and
are refused by the editor. UTF-32 is unsupported.

**F8 Encoding** reinterprets the viewer's loaded bytes, including archive members,
without reading a changed source again. Hex always shows original bytes.
Editor **File → Open with encoding…** (F8) safely rereads the file. Dirty documents
first offer Save / Discard / Cancel; failed saves stop reopening. A successful
reread clears the old undo history and retains the closest valid cursor position.
Generated Unicode views and editor Markdown snapshots cannot be reinterpreted.

F2 preserves the document's encoding, BOM and mixed line endings. New documents
use UTF-8 without BOM. **File → Save with encoding…** converts and immediately
saves, requesting a filename for untitled documents. Unicode formats offer a BOM
checkbox; a newly selected UTF-8 defaults to no BOM and UTF-16 defaults to BOM.
Characters that cannot be represented stop saving without changing the file;
choose UTF-8 instead. No replacement characters or Unicode normalization are used.
Failed conversion does not change the document's current encoding or undo history.

Bounded viewer sources (archive members, snapshots and formatted documents) read
at most 64 MiB of original bytes and bound decoded text to 192 MiB and 1,000,000
lines. Larger regular disk files use the streaming reader described below. Its existing long-line clipping remains. The editor limits both
its Unicode buffer and encoded output to 64 MiB and permits at most 1,000,000 lines.
It refuses oversized documents without silently truncating them. Recovery retains the output encoding and BOM;
old checkpoints remain UTF-8. Encoding choices are document-local, not global or
persisted per filename. Markdown formatting/search operate on decoded text.

## Mouse in a Linux virtual console (GPM)

On a real Linux virtual console DN also uses native console color sequences,
independently of GPM availability. The console has fewer background colors than
a windowed terminal: DN's dark-gray pane surface becomes the available lighter
gray, with contrasting text. Saved palettes are unchanged. Windowed terminals,
SSH and tmux keep the existing extended-color output; setting `TERM=linux` alone
does not enable console conversion. DN does not modify the system console palette.

On a real Linux virtual console such as `/dev/tty1`, DN automatically connects
to an already-running GPM daemon through `/dev/gpmctl`. DN runs as your normal
user. The daemon and socket permissions must be configured by the system
administrator; DN never starts a service or changes permissions. On a systemd
system you can inspect the service with `systemctl status gpm`.

GPM supplies left/middle/right press and release, dragging, vertical wheel
scrolling and Shift/Ctrl/Alt modifiers to the same controls used in a terminal
emulator. DN retains its existing double-click handling. A reversed-cell pointer
follows movement without replacing the editor's text cursor. Wide Unicode
characters are highlighted as a whole; the pointer is excluded from screensaver
snapshots and hidden while a saver or external-command output is displayed.
Consecutive movement or drag updates with the same button and modifiers use the
latest position, avoiding a backlog of obsolete window positions. Press, release,
wheel and modifier transitions retain their order; input processing stays bounded
so dragging does not starve the keyboard.

**Utilities → System Information** shows **Mouse input** and **GPM status**.
On Linux it also lists the input/output device paths from `/proc/self/fd`, the
detected terminal mode, and DN's selected color-output mode. `$TERM` remains a
separate environment value; it does not establish that a virtual console exists.
**Audio support** and **Audio backend** describe the build, not tested hardware.
**Audio device** explicitly reports that it has not been probed: the player opens
the system default output only on Play. Missing device-path information shows
the query error. GPM connection changes update open System Information windows;
Refresh collects a new snapshot without changing configuration or opening audio.
Missing sockets, permission failures and disconnects leave keyboard input working.
DN retries at most once every two seconds while it owns the active console.
Leaving that virtual console or losing GPM cancels held mouse buttons and drags;
returning to DN permits reconnection. External commands receive the console with
DN's GPM connection released.

Linux console detection checks the actual terminal device, not just `TERM`.
Linux PTYs, SSH/tmux, macOS and Windows retain their existing terminal mouse
handling. No GPM shared library, new setting or configuration migration is needed.

### Cyrillic in a Linux tty

DN sends UTF-8, including native filenames and music artist/title metadata. A tty
also needs a compatible display-decoding mode and a font containing the required
glyphs. These are separate from the keyboard layout and the locale. Missing glyphs
often appear as boxes or question marks; UTF-8 decoded as an 8-bit encoding often
appears as several garbled characters for each letter. Compare the same text in
the shell, DN's pane and the player before changing file encodings or music tags.

On Linux, **Utilities → System Information** reports the effective locale
(`LC_ALL`, then `LC_CTYPE`, then `LANG`, ignoring empty values), DN's output format,
the keyboard mode and a short Cyrillic sample. `K_UNICODE (3)` describes keyboard
input only: DN explicitly leaves **Console display decoding** as **Not verified**.
A UTF-8 locale or `TERM=linux` does not establish the console's decoding mode.

**Russian alphabet mappings** checks the 66 Russian letters, including Ё/ё.
**Console frame mappings** checks the 12 basic single/double frame characters.
For example, `64/66; U+0401 U+0451` means Ё/ё have no mappings. Missing lists are
bounded and use ASCII code points so the report remains readable with a deficient
font. Complete mappings do not prove that glyph bitmaps look correct, and this is
not a claim of coverage for every Cyrillic language or all Unicode characters.
Read-only queries run when opening or refreshing System Information, never while
painting or polling the mouse. PTYs are not probed; failed queries show their
native error rather than claiming that letters are missing.

For Ubuntu Server, exit DN and confirm `tty` reports `/dev/ttyN`. Try:

```sh
printf 'Привет, Ёжик! / Test 123\n'
sudo dpkg-reconfigure console-setup
sudo setupcon
```

In console setup choose **UTF-8**, a Cyrillic-capable codeset such as **CyrSlav**,
and a suitable face/size (for example Terminus at a size appropriate to the
screen). Retain the current size when suitable. CyrSlav is a small codeset;
prefer a suitable 256-glyph font when available. Bigger 512-glyph fonts can reduce
the available foreground colors on VGA text consoles. See Ubuntu's
[console-setup manual](https://manpages.ubuntu.com/manpages/noble/man5/console-setup.5.html).
Run the sample again, restart DN and refresh its font mapping report. Compare a
Cyrillic filename in the pane and player, including after switching virtual
consoles or returning from an external command. Setting `LANG=C.UTF-8` alone does
not load font glyphs. Keyboard layout configuration is a separate task.

These are manual administrator steps outside DN. DN never loads a font, changes
keyboard/console decoding modes, rewrites system locale configuration, guesses a
filename code page or transliterates text to hide a missing font. Missing combining
marks or other Unicode glyphs remain subject to the console font and kernel's
rendering capabilities. Music metadata is read without opening an audio device.

### Replacing a file with Save As

Save As asks **Replace / Cancel** when a regular destination file exists. Cancel
is selected initially. Cancelling preserves the buffer, dirty state and undo
history. DN rechecks the approved destination before publishing the staged file.
Files owned or reserved by another editor, links and directory destinations remain
protected. Ordinary F2 saves retain their external-change checks. Large editable
documents keep the existing bounded undo budget and use compatible recovery records.

## Understanding errors and warnings

Core file dialogs identify the failed action and relevant file/archive/configuration
path, followed by the known outcome and a suggested next step. **Cause** retains
original system/library details; those details can use the operating system's
language. DN's explanation and advice follow the selected English/Russian UI.
Long messages use the existing scrollable dialogs; paths are displayed safely.

A preparation failure can say that no changes were published. A running transfer
may have completed some work: review Transfer Center before retrying. Completed
publications remain; cancelled transfers are distinct from failures. Source cleanup
can also be partial, so do not assume all Move sources remain after an error.

A save failure keeps available editor text and its existing recovery safeguards.
A **written / durability unconfirmed** warning occurs after publication: keep the
document open and follow its advice rather than assuming the old file is intact.
ZIP follow-up warnings distinguish a published update from a failed preparation.
Configuration-save errors retain preferences in the running instance; an exit-save
failure cancels exit. DN does not automatically retry or switch applications.

Archive/password dialogs keep their original cause available through existing
F1/Help alongside localized advice. Session-restoration problems remain nonblocking
notices; use System Setup to select restoration, or reopen unavailable files from
panels. Advice to refresh, choose Save As/UTF-8, free space or retry a password does
not bypass confirmations, external-change checks or publication safeguards.

## Session restoration

System Setup → **Restore previous session** offers **Off**, **Panels only**
(default), and **Panels and documents**. The shared choice opens with a click/F4;
Left/Right or Space cycles it. OK applies the draft; Cancel/Esc discards it.

Both panels restore their directories, active side, filename cursor, filter and
scroll against freshly scanned contents. Marks are always cleared. Archive panes
restore their outer disk folder with the archive highlighted. Missing directories
fall back to an accessible ancestor, then the launch directory. Saved locations
normally take precedence over the launch directory; `dn --no-session` bypasses
session restoration for one invocation, while retaining normal saving rules.

Document mode reopens current native disk files in their viewer/editor, restoring
window order, active document, geometry/maximization, cursor/scroll, encoding,
wrapping and Text/Hex/Markdown mode. Source lines, byte offsets and PDF pages are
used, with positions clamped to current contents. Geometry is clamped to the current
terminal. Slow completions do not take focus after user input. Password-protected
PDFs remain locked until explicit activation/input opens their owned prompt.

Untitled/recovered text, SmartPad, archive members, generated previews, tools,
plugins, histories, transfers, passwords, audio state and undo history are excluded.
Dirty editors retain normal Save/Discard/Cancel and crash-recovery behavior; the
session file never contains their text. Save As updates the saved file reference.

**Save desktop** captures the current session; successful normal exit captures it
only when **Save settings on exit** is enabled. Off clears the old snapshot on the
next successful save. **Load desktop** changes preferences only, without restoring
windows or navigating panels. Quit reviews preserve the pre-review layout; cancelled
quit does not publish it. Existing concurrent-instance and atomic-save guards cover
preferences and snapshot together. No autosave of session snapshots is performed.

The optional `[session]` section uses `restore = "off"`, `"panels"` or `"documents"`
and a typed `snapshot`. Configuration version remains 2. Invalid session data does
not invalidate other preferences. Unavailable items produce one summary notice.
Snapshots permit at most 128 documents within the existing 1 MiB configuration
limit; an oversized save reports an error and preserves the previous file.

## Streaming large disk files

F3 automatically switches regular disk files above 64 MiB to a windowed text/hex
reader. It retains at most 4,096 lines / approximately 4 MiB of displayed text per
window, a 16 KiB encoding sample, and a bounded sparse line index. It does not load
the whole source into memory. Arrow/Page keys cross window boundaries; Home/End,
Go to and forward/backward search reach the full file. Search and distant seeks
run in owned background jobs. Esc cancels pending work before closing the viewer;
inactive completions do not activate documents. The status bar says Streaming.

All supported text encodings and mixed CR/LF/CRLF are supported. F8 reinterprets
the unchanged source using the stored encoding sample; identity/size/mtime checks
refuse a changed source rather than mixing versions. Hex uses original bytes and
absolute offsets. Long lines retain the existing display clipping; text search
uses that displayed representation. Sparse-index checkpoints are capped, so very
large seeks may scan from an earlier checkpoint. Source changes require reopening.

Formatted Markdown and PDF remain bounded; large disk Markdown uses source text.
Archive-member and generated/editor-snapshot previews retain their existing memory
limits. Editor buffers and encoded output are bounded to 64 MiB / 1,000,000 lines;
undo retains its existing memory budget, and saves never truncate oversized text.

## PDF text viewing

F3 opens PDF files as extracted, read-only text on Linux, macOS and Windows.
Page separators preserve page boundaries, and the status bar shows the current
page and total page count. F2 controls wrapping; search and next/previous match
work on the displayed text. Go to accepts an original **page number** for PDFs.
F8 encoding is unavailable: PDF fonts and their character maps determine decoding.

Enter and double-click in a disk pane retain normal associations and external
opening. Explicit As Text and As Hex keep their original raw-byte behavior. Quick
View is unchanged. PDF archive members use the same text reader, including members
of password-protected ZIPs after archive authentication. Original PDF bytes remain
unchanged. This does not add PDF editing.

This first implementation extracts text; it does not reproduce visual page layout,
render images, run scripts, open links or load remote resources. Reading order may
differ for columns or complex layouts. Scanned/image-only pages need OCR, which DN
does not provide. Encrypted PDFs open an owned, masked password prompt, with
OK, Cancel and Help. Incorrect passwords can be retried. Cancel (or Esc) closes
the locked PDF and restores the previous document or archive pane. PDF and ZIP
passwords are separate: an encrypted PDF inside an encrypted ZIP asks for each
password in turn. Supported PDF encryption includes legacy RC4 and AES-128/AES-256;
unsupported encryption reports an error. No password is stored in settings, history
or a session-wide cache. Reopening a closed PDF asks again. Successful unlocking
keeps only the displayed document, and password entry buffers are cleared.

Unlocking uses the original, complete encrypted bytes already loaded for this
viewer, even if the disk file or containing archive changes during the prompt.
The source is never modified or written to a temporary decrypted file. Decryption
runs in an owned background task; closing the viewer cancels the pending request
and ignores late results. Empty-user-password PDFs open without an extra prompt.

PDF input is limited to 64 MiB and must be complete. Text output is limited to
64 MiB, 1,000,000 lines and 2,000 pages. Oversized or unreadable PDFs produce an
error rather than parsing a truncated file. Processing runs in the existing bounded
background task pool; cancellation is checked between pages and while emitting text.
These limits bound input/output, not every allocation inside the PDF parser.

## Remote connections

Open **Utilities → Remote connections…** (the plugin can be disabled under Plugins
settings). Choose SFTP, explicit FTPS on port 21, or plain FTP. Enter a profile
name, host, port, username and an absolute POSIX remote directory. For SFTP you
can supply a regular private-key file; the secret field is its passphrase or the
account password. Agent forwarding and SSH-config import are not implemented.

**Connect** runs in the background. **Cancel** stops the request. For a new SSH
host, compare the displayed SHA-256 fingerprint with a trusted source, then choose
**Trust once** or **Trust and save**; Cancel is initially selected. No password is
sent before acceptance. Saved-key changes are refused. **Save profile** writes
metadata to `remote-connections.conf` beside the actual configuration file;
passwords and passphrases remain session-only. **Profiles** opens a selectable saved-profile
list. Use arrows, Home/End or PageUp/PageDown, the mouse wheel, or click a row.
**Select** (Enter or double-click) loads the profile and focuses the secret field;
it does not connect automatically. **Edit** (F2) loads it for editing; **Save profile**
applies changes, including renaming the same record. **New** starts a blank connection
draft. **Delete** (Del) asks for confirmation with Cancel selected. It only removes
saved connection metadata; open connections, remote files and local files remain intact.
Closing the list preserves the current connection draft. Removing a profile keeps
the nearest remaining row selected. Concurrent changes to the edited/deleted profile are rejected; reopen Profiles
to refresh before editing again. Unknown metadata and other profiles are
preserved by locked, atomic updates. Duplicate names are refused.
Do not put passwords in profile names or host fields. FTPS uses public certificate
roots; self-signed certificates are rejected. Plain FTP requires an extra Connect
confirmation and sends both credentials and content unencrypted. FTP/FTPS servers
must support MLSD listings and UTF-8 names; legacy LIST-only servers and legacy
remote filename encodings are not supported.

Each pane has independent remote navigation, marks, sorting, filtering and quick
search. Enter opens a directory or previews a regular file; F3 opens a bounded
read-only preview, including encoding and Markdown handling. F4 downloads a private
working copy; F2 compares the original remote bytes before uploading changes.
Errors retain the editor text. Save As exports to a local path. Remote working
copies are excluded from session restoration and disk-file history. Connections and
passwords are not saved in session snapshots or recovery files. Crash recovery
may retain unsaved text as an untitled local buffer, without a remote path or
permission to write back automatically.

F5 transfers marked items, or the current item. Remote-to-disk uses the other local
pane by default. If both panes are remote, choose an explicit local destination.
Disk-to-remote uploads to the other remote pane; its destination field is a remote
absolute path; the local Tree/history pickers and local disk-space/write-verification
options are disabled for uploads. Copy to Temp Drive
uses the same download path. Jobs appear in Transfer Center and continue when you
navigate away. Cancellation leaves completed items intact and cleans owned staging
where the server remains reachable. Closing a pane does not cancel accepted jobs.

Ask merges directories and prompts for conflicting regular files; Refuse and Skip
retain their existing rules. Downloads publish through the normal native-file
engine. Uploads use a private server directory before publication and recheck
source and destination metadata. SFTP replacement requires the server's
`posix-rename@openssh.com` extension. FTP/FTPS rename and replacement guarantees are
server-dependent; DN does not delete the old file in preparation. Remote servers do
not provide DN's local identity/locking or durability guarantees. A disconnection
may make the last server operation's outcome uncertain; refresh before retrying.

F7 creates a remote directory, rename changes one name, and F8 permanently deletes
a selection recursively after confirmation (no remote Trash). Links and special
files cannot be transferred or edited; directory links are never followed.
Native-only actions ask you to download first. Remote Move between panes is not
supported. Ctrl+PgUp, or `..` at the remote root, disconnects and returns to the
original disk directory. Esc while a pane is loading stops that listing and keeps
the remote location and cached view.

**Panel → Reconnect remote panel…** requests credentials again for the same server
and current directory. It preserves the filter, cursor, marks and scroll where
still valid, changing only the captured pane. Passwords are never saved. Accepted
transfers retain their original session and are not replayed. Wait for a busy
connection to finish before reconnecting. The pane distinguishes disconnected,
busy and ready states based on observed operations, without a continuous probe.
Permission or missing-directory errors retain the view and do not by themselves
mark the connection disconnected. Help in the connection dialog includes the
last connection cause.

Directory listings are bounded to 10,000 entries and 8 MiB of names per directory;
recursive transfers/deletion to 100,000 items and 512 levels; individual transfers
to 64 GiB. Eight dedicated network workers are available. A busy connection reports
that it is in use rather than allowing unbounded queued requests. Network calls
have finite timeouts; cancellation can wait for the current call to return.

**SSH terminal** uses the installed OpenSSH `ssh` program with literal arguments,
not a constructed shell command. Its authentication and known-hosts store are
OpenSSH's own. DN suspends terminal ownership and restores it after exit. SFTP,
FTP and FTPS browsing do not require external command-line clients.

**Utilities → Network Information** collects local interface state, MAC, IPv4/IPv6,
default gateway, DNS and MTU in its own window. Home, executable, configuration,
recovery, Temp Drive and system temporary paths remain in System Information.
The interface dropdown initially selects the default-route adapter, or the first
available interface. Select another adapter with the mouse or Tab and Enter; use
arrows and Enter to apply, or Esc to cancel. Refresh requests a new background
snapshot and retains the selected interface when still available. Link state is not
proof of Internet connectivity; DN does not send a public connectivity probe.

Download and upload rates update automatically about once per second for the
selected adapter, including traffic from other applications, local networks,
loopback or VPNs as reported by that adapter. Values use bytes per second (B/s,
KiB/s, MiB/s and larger units), not bits per second or an Internet speed test.
Two counter samples are needed initially and after switching or refreshing;
Measuring is shown until a valid interval is available. Counter resets and long
gaps restart measurement. Unavailable counters are labelled explicitly, with
the reason in the scrollable details; sampling retries in the background.
Metadata still uses the Refresh snapshot. Closing the window stops sampling.

## Nearby DN transfers

**Send text…** sends links or multiline Unicode text to the selected receiver or
manual address. Its owned composer provides **Paste / Clear / Send / Cancel**;
Enter inserts a newline and Tab moves between controls. The limit is 64 KiB of
UTF-8; oversized input is refused without truncation. The recipient is captured
when the composer opens. Cancel/failure retains the draft until Nearby closes.

Receive and bilateral pairing are required. The receiver first approves an offer
showing sender and byte count, then previews the received text and chooses
**Copy / Dismiss**. Copy updates the system and internal clipboard where available,
or only DN's internal clipboard in a console. Nothing changes the clipboard or
opens a URL automatically. A preview remains until dismissed and blocks another
offer. Sender confirmation means the other DN retained the text, not that it was
copied; a missing receipt leaves delivery unconfirmed. Text uses no temporary file,
transfer job, persistent history or clipboard synchronization. Both peers must
support text sharing; existing file transfers remain compatible.

**Test connection** verifies reachability and bilateral pairing without selecting or sending files. Enable **Receive** on the other DN; both versions must support connection tests. Select a receiver or enter its manual details first. Edit **This DN** and press Enter for a session-only nickname (blank restores the anonymous default). **Device info…** shows the full public identity and local interfaces/IP:ports. Nicknames are discovery hints, never proof of identity.

Open **Utilities → Nearby transfers…**. No sockets or discovery start simply
because the plugin is enabled or the window opens. Choose **Receive** to advertise
and accept pairing requests, or **Use panel selection** to discover receivers.
**File → Send to nearby DN…** captures the originating panel and visible marked
native entries, otherwise its current entry. Changing panels afterward does not
change the captured sources. Archive/remote entries require extraction/download.

Select a discovered receiver and **Send selected…**, or paste its **Copy connection
details** value into the manual field and choose **Connect**. Details contain the
authenticated endpoint identity and literal LAN IP addresses/ports, including
IPv6 link-local scope. Internet destinations and DNS names are rejected. There
are no relays, public address lookup, port mapping or internet probes. Multicast
and direct UDP may need firewall permission; DN does not change firewall rules.

**Refresh** rescans the eligible local interfaces and restarts discovery, preserving
captured files and the selected receiver identity when it reappears. Starting a VM
or connecting another local interface no longer requires restarting DN. Endpoint
bindings are rebuilt only while idle, retaining the in-memory identity and trust.
During pairing or a queued/active peer transfer, **Network refresh pending** waits
until that session ends. Closing Receive still stops advertising immediately.

The status line distinguishes Receive off, advertising, searching, no announcements,
receivers seen but filtered, binding failure and discovery failure. Counts show
seen / usable / filtered identities. No announcements means none were received;
it does not diagnose a firewall or prove multicast is blocked. Discovery continues
after that notice. Connection timeouts are reported separately.

Manual cards may contain several addresses: syntactically valid addresses outside
the connected LANs are ignored when another eligible address exists. Malformed
cards are rejected. Remote IPv6 link-local interface numbers are translated into
eligible local scopes rather than assumed to match. This remains a connected-LAN
feature; a VM's internet access alone does not establish a supported host–guest
UDP path. Use UTM Shared Network with host isolation disabled and a directly
connected host/guest subnet. Networks that block announcements can use manual
details if direct UDP is available; routed/NAT-only peers remain unsupported.

Compare **all eight digits** on both computers before choosing **Codes match**.
The code comes from the established encrypted connection, not a value supplied by
the other peer. Reject a mismatch. Unconfirmed pairing expires after two minutes.
Default names identify a random DN session; explicit nicknames are also not proof of trust. Verified
endpoint identities are remembered in memory until DN exits; the receiver must
still approve every offer. One peer session at a time prevents crossed sends.

The receiver sees the item count, payload size and a scrollable preview of the
first 100 entries. Choose an existing local destination, using **Tree…** if useful,
and **Accept**, or **Decline**. A native panel supplies the initial directory;
otherwise an explicit destination is required. Incoming offers stay in this
window without taking focus. Closing it cancels unaccepted work and stops
advertising. Accepted jobs continue independently in **Transfer Center**, which
owns cancellation, queueing, existing-file replacement prompts and results.

Offers retain root names, descendant hierarchy, hidden files and empty folders.
Only regular files and real directories are sent. Links, reparse points and
special files are refused. Each offer is bounded to 100,000 entries, 64 GiB of
payload, 512 directory levels and 16 MiB of manifest data. Names must be portable
between supported platforms; conflicting/case-colliding output names are refused.

Files stream with bounded buffers and incremental BLAKE3 checksums into private
staging on the destination filesystem. DN checks source/destination identities,
lengths and checksums before publication. Ask merges directories and prompts for
file replacement; explicit Refuse/Skip retain their normal directory rules.
Replacement files remain staged, and compatibility-volume publication retains its
mandatory verification. Available modification times are retained; ownership,
privileged permissions and Windows ACLs are not imported. There is no additional
whole-transfer spool, blob database or temporary ZIP.

Cancellation or disconnection removes owned incomplete output; already published
files remain. Compatibility publication can leave an incomplete new file after a
crash or power loss, as with normal Copy. Sender success requires the receiver's
final receipt. If it is lost, delivery is **unconfirmed**: inspect the destination
before retrying. No persistent trust, automatic acceptance, remote browsing,
source deletion, move or restart/resume is provided.

## Experimental DOS and acoustic plugins

Both plugins are **disabled by default**, including upgrades without an explicit
saved choice. Enable them in **Options → Configuration → Plugins**. Enabling
alone starts no emulator, opens no audio devices and starts no networking.

- **DOS launcher (Experimental)** uses an installed **DOSBox, DOSBox-X or
  [DOSBox Staging](https://www.dosbox-staging.org/)**. Open
  **Utilities → DOS launcher…**, choose **Find emulators**, then select an installed
  emulator or enter its executable path. A blank path selects automatically,
  preferring Staging, then DOSBox-X, then classic DOSBox. Discovery checks PATH,
  common installation locations, and Linux Snap/Flatpak exported launchers.
  **File → Run in DOSBox…** starts the current regular COM, DOS EXE or BAT in
  a separate graphical window. **Open DOS programs with DOSBox** enables
  Enter/double-click for COM and DOS MZ before associations. Windows PE/NE/LE/LX
  executables are excluded; BAT remains explicit. Ctrl+Enter and
  **Open with default app** bypass DOS handling. Global emulator settings are
  retained; automatic game-local configuration loading is disabled.
  **DOS settings…** edits one shared profile: CPU speed (inherited/fixed/maximum),
  fixed cycles (50–2,000,000), memory (inherited or 1/2/4/8/16/32/63 MiB), and
  windowed/fullscreen display. Everything initially inherits emulator settings.
  Settings OK updates the launcher draft; launcher OK commits it through normal
  configuration saving. Reset affects only the draft. Changes apply to subsequent
  launches, not running games. DN loads a private fragment after user settings;
  it never edits emulator/game configuration files. The fragment is removed after
  observed emulator exit; if DN exits first it is retained for OS temporary cleanup.
  No emulator is bundled; a graphical session is required. **Check DOSBox**
  checks the unsaved path and profile draft without starting a game or testing graphical
  output. Checks are cancellable and do not save preferences. Errors retain
  bounded diagnostics in the launcher and Help; inactive results do not steal
  focus. Closing the launcher cancels pending checks, not games already started.

  **Window resolution** defaults to **Automatic**, preserving emulator settings.
  Fixed starting sizes are 640x480, 800x600, 1024x768, 1280x960, 1600x1200 and
  1920x1080. This controls the window, not the DOS video mode or fullscreen
  resolution; desktop bounds, aspect correction and OS DPI scaling may adjust it.
  Classic DOSBox/DOSBox-X `surface` output may ignore sizing; DN leaves renderer
  selection to the emulator. Staging 0.83+ uses `window_size`, earlier versions
  use `windowresolution`. Unknown Staging versions require Automatic or a
  verifiable version for explicit sizing. Reset and nested OK/Cancel work normally.

  **DOS settings… → DOS drives…** adds one optional extra drive for ordinary DOS
  launches: **Off** (default), **DN Temp Drive**, or a chosen real **Folder**.
  Choose **D:–X:**; DN reserves C: for the program and Y:/Z: for emulator utilities.
  The selected extra letter is unmounted and remounted for this launch. Mounted
  files remain real and writable; DN does not erase them. Temp Drive is DN's
  existing persistent storage and is created only on launch, not while editing
  or checking settings. **Browse…** uses an owned Directory tree picker.
  The emulator's host working directory becomes the shared folder, with a native
  `MOUNT <letter> .` command to preserve Unicode paths; relative commands in the
  user's autoexec resolve from that folder. The launched program's absolute path
  is retained, and its directory remains C:. Global configuration and game-local
  suppression remain in place. Nested OK applies to the settings draft, launcher
  OK applies preferences, and normal Save desktop/save-on-exit persists them.
  Windows 9x image booting does not use this extra mount.

  **Windows 9x…** on the DOS launcher manages up to **32 saved disk images**,
  each with its own edition, RAM, DOSBox-X path, fullscreen, mouse, SB16 and
  Voodoo settings. **Saved image** opens a selector, including **New image profile…**.
  **Save profile** writes immediately through the locked configuration store,
  independently of **Save settings on exit**; unrelated unsaved preferences are
  not written. **Remove profile** removes the entry, keeping its image file.
  Cancel discards unsaved edits and retains profiles already saved. The old single
  image is retained as a profile when loading an older configuration.
  **Boot Windows** is on the main launcher and uses the selected saved profile.
  Use an existing installed Windows 95/95 OSR2/98/98 SE partitioned FAT raw HDD
  image (`.img`/`.ima`) and DOSBox-X. **Check** verifies the tool and header, not a
  working Windows installation. The guest **writes to the image**: keep a backup
  and close other emulators. Normal DOS settings remain independent. The normal
  CPU core may be slow, especially on ARM; guest networking and host-folder
  conversion are disabled and user autoexec is skipped. No installer, disk image
  or Windows license is supplied.
- **Acoustic transfers (Experimental)** requires a build with
  `cargo build --release --locked --features acoustic` and is disabled by default.
  **Send opens only the speaker; Receive opens only the microphone.** No return
  audio or synchronized handshake is required. Enter the same strong passphrase
  on both computers. Numbered blocks repeat in a carousel, so missing blocks can
  be collected on later repetitions. Choose 1/2/3 repeats or Until Stop.
  Send **UTF-8 text or one regular file up to 1 MiB**. Compression is used when
  smaller; **Estimate** calculates playback time without opening devices.
  Normal/Fast/Fastest profiles are available, but large files can take hours or
  days. **Export WAV… / Receive WAV…** work without playback or audio devices.
  Export streams standard WAV, using RF64 for large recordings; import accepts PCM16/24/32 or float32,
  1–8 channels, 8–192 kHz, up to 64 GiB. Use finite repeats for export.
  Argon2id and XChaCha20-Poly1305 protect the envelope. Only verified data reaches
  local Accept/Save review; existing files retain guarded replacement handling.
  The sender reports **Transmission finished**, never confirmed delivery.
  Passphrases, drafts and previews are session-only. Protocol 2 requires updated
  DN at both ends and is incompatible with the previous bidirectional modem.
  Real speaker/microphone reliability remains unverified.

The acoustic feature uses CoreAudio on macOS, ALSA on Linux and WASAPI on
Windows. Linux builds need the same pkg-config and ALSA development packages as
music playback; `--no-default-features --features acoustic` builds the modem
without the music engine. Neither Estimate nor WAV operations opens an audio
device. Live audio pauses DN music and resumes it only if the original player
state remains unchanged. No system volume is changed.

For live reception, start Receive before Send, or repeat long enough for a late
receiver to collect every block. Corrupt frames are ignored; duplicate blocks do
not inflate progress. An input overrun discards the damaged decoder state and
allows subsequent repetitions to repair reception. Stop cancels collection.
There are no return packets, receiver acknowledgements or delivery receipts.
A completed receiver closes its microphone before local review. Accept retains
text or saves the verified file; Decline discards it. Replay of a valid recording
is possible: passphrases authenticate contents, not freshness or an independently
verified sender identity. Choose a strong passphrase outside the audio channel.

WAV export stages privately on the destination filesystem and uses the shared
Replace/Skip/Cancel protections before publication. Cancellation cleans owned
incomplete output; completed publications remain. Export is streamed rather than
building an hours-long waveform in memory. Standard RIFF and RF64 recordings are
read incrementally; compressed audio files must first be converted to supported
PCM WAV. Live and recorded receivers use the same bounded authenticated protocol.

One active collection retains at most a 1 MiB payload plus bounded framing and
compression overhead. There is no folder/multiple-file support, archive/remote
source handling, automatic acceptance, persistent trust or restart/resume cache.
Extract/download first. Faster profiles are experimental; quiet-room tests and
real devices are still needed. Echo cancellation, noise suppression, microphone
permissions and clipping can prevent reception. Raising the size limit does not
raise the modem's data rate. The manual Rust-check workflow covers the optional
feature without audio hardware; unified Intel release validation stays lighter.


## Video Merge

This plugin is **disabled by default**, independently of other plugins. Enable it in Options → Configuration → Plugins. Enabling it does not
start a process. It works on macOS, Linux and Windows through separately installed
FFmpeg/FFprobe, without a Rust feature or bundled video libraries.

Install a build containing the encoders you need: `brew install ffmpeg` on macOS,
`sudo apt install ffmpeg` on Debian/Ubuntu, an appropriately enabled FFmpeg build
on Fedora, or a Windows FFmpeg installation whose `bin` directory is on PATH.
Both tools are required. Settings permits explicit native executable paths;
BAT/CMD wrappers are not accepted. DN never installs software or invokes a shell.

Select visible marked local files/folders, or the current item, then File → Merge
videos. Opening Utilities → Video Merge also captures visible marked local files
and folders; without marks it opens an empty tool. Reactivating an already-open
tool preserves its list. Add file uses DN's native picker; Add folder uses Directory tree. Supported
extensions are MP4, MOV, MKV, WebM, MTS, M2TS and TS, checked through FFprobe.
Include subfolders is off initially. Hidden video files are included; directory
links are never followed. Folder clips use natural filename ordering, while
explicit file selections retain their panel order. Move up/down sets merge order.

Choose an MP4 output filename with Browse or the input field. Analyze scans,
streams BLAKE3 hashes to exclude exact duplicates, probes video/audio and shows a
conversion summary. Start is available after successful analysis; edits require
reanalysis. Work stays responsive and continues when switching windows. Stop
cancels it, and closing an active job asks for cancellation first.

Auto uses stream copy only for compatible H.264/HEVC streams and AAC audio in MP4.
It preserves encoded quality and timing, including fractional or variable frame
rates. Otherwise conversion proposes the first clip's display size and exact
fractional FPS. There is no automatic 1080p conversion, 30-FPS rounding or 60-FPS
cap. Settings opens a readable Processing selector: Automatic, software H.264/H.265,
and available platform hardware encoders. Automatic preserves compatible stream
copy first; conversion prefers verified hardware H.264. Explicit choices request
conversion. Match source resolution/frame rate are enabled by default; turn them
off to enter custom values. Advanced holds software CRF (18/20 by default),
Fast/Medium/Slow software presets, hardware bitrate in Mbps and tool paths.
Hardware Auto bitrate scales from H.264 60 Mbps at 4K/60; H.265 uses two-thirds.
Higher bitrate generally increases quality and size; it is not equivalent to CRF.
Encoder discovery starts when Settings opens. Missing or unusable hardware has a
reason; actual output dimensions are checked during Analyze. Automatic can use
software with a notice before Start; a running job never silently changes encoder.
Aspect ratio, rotation, AAC stereo normalization and silence for missing audio
are retained. Hardware encoding does not make CPU HDR tone mapping hardware-based.

Test speed compares software and verified hardware on a private sample of up to
ten seconds (first HDR clip, otherwise first clip), with a 60-second limit per
sample. It never publishes samples or changes your processing selection. Its
conversion estimate is approximate: clips differ, and joining/validation add time.
The main window shows conversion percentage, elapsed job time and estimated
conversion remaining. Waiting for confirmation pauses rate estimation, not elapsed
time. Joining and validation show their phase with remaining time estimating;
completion, cancellation and failure retain total elapsed time. Size estimates are
approximate video payloads and exclude audio/container overhead. Software CRF output
size cannot be predicted in advance.

Compatible HDR/10-bit clips retain their encoded quality through stream copy.
When conversion is required, PQ/HLG HDR is automatically tone-mapped to SDR
BT.709, and 10-bit SDR becomes 8-bit SDR. A notice explains the conversion without
blocking Start. Dynamic HDR metadata is not retained on conversion. The built-in
CPU filters require no additional color-processing library. Subtitle,
data and extra audio/video tracks are not included.

FFmpeg writes private destination-side work and staging files. DN rechecks source
identities/content, validates the merged output and uses the same guarded
publication/compatibility helpers as Copy. Existing outputs require Replace or
Cancel, with Cancel focused. Old files remain until a complete replacement is
published. Changed destinations, corrupt clips and tool failures stop the job;
clips are never silently skipped. Stop removes owned incomplete work, while
completed publications remain. Publication durability warnings are separate from
pre-publication failures. On compatibility filesystems a crash can leave a partial
new file, as with ordinary compatible Copy.

Export timeline CSV is optional and initially off. It includes clip names, order
and normalized segment start/end/duration, without GPS or absolute paths. The
video and CSV are separate publications; a CSV failure does not undo a completed
video. No work is cached for restart/resume. Bounds are 10,000 clips, 100,000 scan
entries, 512 directory levels, 64 KiB of probed metadata per clip and 16 MiB per job,
8 MiB per process capture and 24 hours per process.
Settings OK applies tool paths through normal Save desktop/save-on-exit rules;
Cancel/Esc discards its draft. Other merge settings last only for this window.

## Bluetooth transfers

Bluetooth transfers is a built-in plugin, enabled by default on macOS, Linux and Windows.
Disable or re-enable it in **Options → Configuration → Plugins**. A saved disabled
choice is preserved. Enabling it does not power on a radio, initiate pairing,
advertise a receiver or open devices at startup.
**Utilities → Bluetooth transfers…** opens its independent window.

1. Pair the computers using system Bluetooth settings. Both must support Bluetooth
   Classic/RFCOMM; a BLE-only adapter is insufficient.
2. Mark native regular files in a pane, or place the cursor on one file, and open
   Bluetooth transfers. The queue captures that selection. **Use selected files**
   recaptures it; **Remove** removes the highlighted queued item.
3. On the receiving DN, choose **Receive**. On the sending DN, **Refresh** the paired
   device list, select the receiving computer, then choose **Send queue**.
4. The receiver reviews each filename and declared size, edits the existing local
   destination directory if needed, and chooses **Accept / Decline**. Acceptance
   is explicit; device names alone are not proof of identity.
5. Existing regular files prompt for replacement or skipping. Links, junctions
   and directory conflicts are refused through shared destination guards. Skipping
   leaves the original intact and continues the sender's queue.

Only files are supported: no directory traversal, symlinks, archive members or
remote-panel paths. Names use strict Unicode and portable filename validation.
The queue is session-only, bounded to 256 files of at most 4 GiB minus one byte each
(the standard OBEX Length header is 32-bit). Data is streamed in bounded packets;
sources are safely opened and revalidated. Receivers stage on the destination
filesystem and publish through the existing overwrite and compatibility guards.
There is no automatic retry, persisted queue, move or resume support. Modification
times and extended metadata are not exchanged in this first version.

Before acceptance, **Stop** or closing Bluetooth cancels listening. Accepted
incoming files and submitted send queues belong to **Transfer Center**: use
**Transfers** to open their progress, cancellation and replacement prompts.
Incoming per-file approval stays in Bluetooth. Closing that window or disabling
the plugin rejects new offers while accepted work continues. Waiting reception
shares the existing receiver-decision timeout; a paused queue cannot wait forever.
Cancelling in Transfer Center removes incomplete owned output; completed files
remain. Normal exit offers the shared wait/cancel choices. Native calls may need
to return before cancellation finishes. Transfer history distinguishes completed,
skipped, cancelled, failed and unconfirmed delivery.
The sender reports success only after each file's final receipt. If that receipt
is lost, delivery is **unconfirmed**, not proof that nothing was written.

DN negotiates an OBEX extension for receiver-decision keepalives. Approval and
replacement share a ten-minute budget; waiting messages do not authorize payload
transmission. Older peers without this extension share a 110-second budget.
Cancellation remains available while waiting. A session-close failure after final
file receipts is a warning, not a reversal of confirmed delivery.

The wire format uses OBEX Object Push. A private DN discovery UUID selects
DN's receiver rather than a competing system file receiver. This milestone is
DN-to-DN only: Android/system interoperability and iPhone integration are outside
its tested scope. Bluetooth provides system pairing/link security; DN does not
reuse Nearby identities or Acoustic pairing. No Wi-Fi, LAN discovery, relays or
internet services are used. Acoustic remains separate and off in normal builds.

Linux uses BlueZ's system D-Bus Profile API, including from a text console. The
Bluetooth daemon and suitable permissions must be available; DN does not start
services or change policies. macOS uses IOBluetooth; allow Bluetooth access to the
terminal/application running DN when requested by the system. Windows uses its
Bluetooth Classic stack and drivers. A disabled/missing adapter, permission or
service failure is shown as an error; no other transport is silently substituted.
Protocol, private-stream, platform-compilation and UI checks do not establish
real radio interoperability: check actual two-device transfers separately.

## Image viewing

F3 opens PNG, JPEG and WebP files in DN's internal **image viewer**. It preserves
DN windows, palettes and focus. F2 fits; F3 selects 100% (one source pixel per
column, with aspect correction); F4 rotates clockwise; F5/F6 zoom; arrows pan; F8 switches
colored half-blocks/ASCII; Esc/F10 closes. Rotation never changes the file.
Transparency uses a checkerboard and JPEG orientation is applied automatically.
Background-prepared, alpha-aware filtering smooths reduced previews. Proportions
use OS-reported cell dimensions when available; otherwise the 1:2 cell estimate
is retained. These read-only measurements run at startup, resize and terminal
resume, never while painting; verified Linux consoles retain their fallback.
The portable 256-color cell preview works on macOS, Linux and Windows, including
Linux tty through DN's existing console color conversion. It is a low-resolution
preview; this release sends no Kitty, Sixel or iTerm2 graphics. Choose ASCII if
the console font lacks half-blocks. Input is bounded to 64 MiB, 33,554,432 pixels
and 32,768 pixels per side. Corrupt/oversized images report an error. Only the
first WebP frame is shown. Enter associations, explicit As Text/As Hex and Quick
View remain unchanged. Archive image preview, animation, SVG, HEIC and RAW are
outside this first version.

## Experimental Note Trainer

Note Trainer is a separate optional build, disabled by default in Plugins
and excluded from the normal build. Build with
`cargo build --release --locked --features note-trainer --target-dir target/note-trainer-release`
and run `./target/note-trainer-release/release/dn` (Windows: `dn.exe`). Enable
**Note Trainer (Experimental)** in Options → Configuration → Plugins, then open
its Utilities entry. Settings retain normal OK/Cancel and saving rules. An
uncompiled build marks the setting unavailable; it can disable an explicit saved
choice but cannot newly enable it. `--no-default-features --features note-trainer`
also works: neither music playback nor acoustic transfers is required.

Opening/enabling alone opens no device. **Listen** opens the system-default
microphone (CoreAudio/ALSA/WASAPI); **Stop**, closing, disabling or exiting releases
it. Input stays in bounded memory; there is no audio file, network transmission
or persistent practice history. Other documents remain usable without microphone
results taking focus. System input/privacy settings select the microphone and
permit DN or its terminal to access it. Linux requires pkg-config and ALSA build
libraries even without music. The current input must offer 16–192 kHz PCM and
1–32 channels; unsupported/default-device failures show a cause, with explicit
Listen retry rather than automatic restart.

Live shows the detected single note, octave, frequency, cents and periodicity
confidence, relative to A4=440 Hz (middle C=C4). Confidence is an algorithm score,
not a guarantee. The two-octave piano follows the note; **>** marks heard and
**\*** marks the exercise target. Practice starts with C4 and cycles white-key
challenges in the selected octave (C2–C6); **Sharps** includes black keys.
**Next note** starts another challenge, and clicking a visible piano key sets a
specific target. Play steadily: a challenge scores once when the nearest note matches; the cents
readout is advisory rather than an additional tuning test.
Repeating the same target while holding it requires release or another note
first. Progress resets when the window closes. Live mode keeps exercise-only
controls disabled. F1/Help explains controls and includes the original error.

Play one note at a time. The keyboard must be audible to the microphone; a
MIDI-only connection supplies no audio. Pause background music and reduce noise.
Clipping means lower input gain or move the microphone. Quiet sounds, sustain,
harmonics and extreme notes can confuse detection. This is experimental learning
assistance, not a certified tuner, chord recognizer or transcription tool. DSP
and fake-worker tests do not establish real-instrument reliability. Below 80×25 DN shows its global resize notice; capture stops and requires
Listen after restoring the terminal. F10 can exit from the small screen. Markers and
shared palette roles preserve meaning with custom colors and Linux tty.

## Cache and temporary directories

Utilities → Cache and temporary directories… is a default-enabled
plugin on macOS, Linux and Windows. Opening performs bounded location discovery,
not recursive analysis. Standard user/system caches, temporary directories and
logs are candidates for inspection, not a recommendation to delete them.
Missing, inaccessible and unresolved paths are shown separately; recognized
aliases are deduplicated. Windows uses native known folders, Linux respects an
absolute XDG_CACHE_HOME (otherwise ~/.cache), and macOS uses Library caches/logs.

Analyze scans the selected accessible location; Analyze all visits them
sequentially. Stop or Esc cancels; a second Esc closes. Title-close or disabling
cancels work. Other documents remain usable without background focus changes.
Arrows, Home/End, page keys and wheel select rows; Enter/Open/double-click opens
in the originating pane without closing the plugin. Copy path uses the existing
system/internal clipboard. Help includes the selected location's original cause.

Sizes include hidden entries and count regular-file lengths, separate hard links
and link metadata without following links or Windows directory reparse points.
Each root stays on its filesystem. The shared limits are 20,000 directory records
and 512 levels per location. Progress, skipped entries, excluded mounts and
partial/cancelled/limited results are explicit. Refresh rediscovers paths and
marks retained measurements stale. Cancelling Refresh retains the previous list
and measurements instead of publishing an incomplete catalog. Open, Enter and
double-click all reject locations marked Directory changed; Refresh first. If
the originating pane is loading, Open explains the wait and does not navigate.
Worker startup errors remain available in full (within the diagnostic bound) in
Help, alongside the short notice. Snapshots are session-only and can become
outdated as applications run. Locations can overlap; there is no grand total.
Apparent sizes are not allocated or reclaimable space. Analysis does not change
files, and no elevated access or automatic scans are used.

macOS also lists curated developer storage: Xcode build output and archives, iOS
device support, simulator data/assets, Cargo caches, installed Rust toolchains,
Gradle caches/distributions, npm, Maven, pip/uv defaults, Android SDK and
virtual devices. Archives, simulator data and installed tools are explicitly
labelled; they are not disposable caches. No projects are searched
automatically.

Developer paths honor absolute `CARGO_HOME`, `RUSTUP_HOME`, `GRADLE_USER_HOME`,
`npm_config_cache` (then `NPM_CONFIG_CACHE`), `ANDROID_HOME` and `ANDROID_AVD_HOME`.
Missing/relative overrides use the standard home-relative locations; configuration
files are not parsed. Maven, pip and uv entries refer to their default locations.
Custom project build directories and package-manager configuration may live elsewhere.
Nested locations can overlap the general cache rows: analyze individual entries
when a repeated scan is unnecessary. Installed SDKs/toolchains and release archives
may be essential; DN neither deletes them nor recommends deletion.

macOS application storage is also available: `/Applications`, `~/Applications`,
shared/user `Library/Application Support`, user `Library/Containers`,
`Library/Group Containers` and `Library/Application Support/MobileSync/Backup`.
Installed apps, application data and device backups are clearly labelled as
potentially valuable. Backups overlap Application Support; there is no combined
total. These entries do not provide uninstalling or cleanup.

Application locations are appended after developer locations. Missing paths remain
visible; redirected homes use the same native HOME resolution. Analysis is always
explicit and bounded, including inside application bundles. System applications
under `/System/Applications` are excluded. No application enumeration or per-app
breakdown is performed, and Linux/Windows catalogs are unchanged.

Where **Clean…** is available, select the user-cache location to review regular
files unchanged for at least seven days, then explicitly **Move to Trash**.
Cancel is selected initially. Directories, recent files, links, mounted paths,
installed apps, application data and backups remain untouched. Cleanup is
limited to privately controlled cache data beneath the home folder; no custom
folder or Clean all action is offered. Trash failures never fall back to
permanent deletion. Completed moves remain in Trash after Stop or cancellation,
and may still occupy disk space.

Reviews are session-only and bounded to 10,000 files, 100,000 visited entries,
20,000 directories, 512 levels and 4 MiB of native paths. Limited reviews are
labelled partial. Hidden old files can qualify; multiply linked files, writable
shared entries, special files and inaccessible entries do not. Native mount
identities must be available; other mounts, including bind mounts, are excluded.
The cache root, ancestors and each reviewed file are rechecked before Trash.
Changed files stop remaining work; completed Trash moves are retained. Cache
files can still be in use, so review the list before confirming. Eligibility uses
modification time, not creation or access time. The offer covers only the
inspected candidates; a bounded review is not an unlimited cache inventory. Refresh/Analyze
updates stale measurements after cleanup. Closing the window or disabling the
plugin cancels remaining work.

Cleanup review has per-file checkboxes: Space/click toggles a file, and Select
all/none changes the draft. Files start selected, Cancel stays focused, and Move
to Trash is disabled with nothing selected. Only checked, identity-pinned files
are moved; unchecked files are not revalidated as deletion sources. Preparation
reports scanned/eligible counts and separates recent files, policy exclusions
and unreadable entries. Limited/incomplete inspections are labelled even with no
candidates; a failed inspection is not an empty result. Help retains the last
cleanup summary and original errors after Analyze or Refresh.

Unreadable entries retain a bounded first original cause in Help. An inaccessible
root fails inspection without offering candidates; unreadable descendants produce
a partial offer of inspected candidates. Select all applies only to this bounded
review, never unknown or excluded entries. Selected bytes use captured metadata;
changing an unchecked file does not prevent unrelated checked files from moving.
Cancelled/failed jobs keep confirmed moves in Trash, report unchecked and
unconfirmed counts accurately, and never retry or permanently delete files.

### Cleanup review search and sorting

Find filters the captured review's relative paths without case sensitivity.
Name sorts ascending; Size places larger files first; Age places older modified
times first. These controls do not reread files or change checkbox selections.
Hidden checked files remain included: Select all/none operates on the entire
review. The selected count and apparent-byte total remain visible alongside the
shown count. Sorting preserves the highlighted native file where possible.
Search input is bounded to 128 characters. Enter in Find never confirms cleanup.

### External-drive transfer errors

Free-space checks preserve a typed insufficient-space result and retain the
original cause when the capacity query fails. Typed read-only, file-size-limit
and connection errors receive applicable advice; a generic I/O error is not
assumed to prove disconnection or an unsupported filesystem operation. FAT32's
per-file limit is explained for a file-too-large error, without guessing the
filesystem from its name. These are advisory explanations, not new driver probes.

Transfer Center Details and Copy details retain recorded item/skip counts,
phases, original causes and established publication outcomes. Copied/published
Move destinations do not prove all source removals completed. Review both
locations before starting another transfer. Completed items remain after failure
or cancellation, and failed work is not retried automatically. Durability
warnings after publication keep their existing separate handling.

## Update notice in About

Opening About starts one bounded background HTTPS check per session against the project’s latest published stable GitHub release. A newer version adds a red notice (click it or press U to open the fixed GitHub latest-release page); current, unavailable, draft and prerelease results add nothing. No startup check, automatic download, installation, credentials, filenames or paths are sent. Closing About does not open another dialog or change focus when the check finishes. Publishing only to crates.io does not update GitHub release metadata.

### When settings cannot be saved

The error dialog shows the configuration path, original cause and recovery steps.
**Retry saving** explicitly tries the normal guarded save again after you fix the
cause. It retains current preferences, does not reload or overwrite externally
changed settings, and does not resume a cancelled exit. A repeated failure replaces
this error rather than stacking another copy. Close remains the safe default.
Close it with Close or Esc to keep working; accepted preferences stay in memory.
For an external-change conflict, Load desktop replaces current preferences with
the saved ones: note changes you want to reapply before loading. Reloading does
not repair permissions, a read-only filesystem or insufficient disk space.

For a lock, first let another instance finish saving. Remove the adjacent `.lock`
file only after confirming no other DN instance is saving. DN never removes it
automatically. To leave without saving settings, close the error and turn off
Save settings on exit in Options → Configuration → System Setup for this session.
Normal document-save and transfer exit guards still apply.

### Permanent deletion and permissions

Permanent deletion reports the failed removal step and item in its original cause.
Completed removals cannot be undone by DN; remaining items are not automatically
retried. DN does not change permissions or request elevated access to force deletion.
On Unix, deleting an entry requires appropriate access to its containing directory
and ancestors; a file's own write bit is not sufficient. ACLs, sticky directories,
immutable flags and read-only mounts can also prevent deletion. On Windows, check
delete permissions, read-only attributes and handles held by other applications.
Directory links and Windows directory reparse points are removed as entries, never
recursively followed. Review and refresh before repeating a partially completed job.

Deletion errors show the recorded number of deleted items. **Copy details** copies
that report through the OS/internal clipboard bridge without closing it. **Open
containing folder** closes the error and opens the failed item's parent in the
currently active file pane, preserving the opposite pane and highlighting the item
if it still exists. These actions never repeat deletion. Deletion keeps its
existing confirmation/error flow; it is not added to the Copy/Move queue.

### Transfer interruption outcomes

Transfers check cancellation immediately before file publication. Read/write or
verification failures remove owned unpublished output and retain Move sources;
completed files from earlier items remain. If publication succeeds but syncing the
destination directory fails, recorded details identify the published destination,
unconfirmed durability and retained source. Review both locations before retrying;
a failed transfer is never automatically replayed.

### Compress a video or merge list to MP4

Video Merge accepts a single regular video as well as a list. Add the sources,
choose **Settings → Processing → Compress MP4 — software H.264**, choose a distinct
`.mp4` output filename, then **Analyze → Start**. This explicit preset always
re-encodes; it never uses stream copy or switches to hardware encoding. Default
quality is CRF 23, with source resolution and exact FPS retained unless changed.
Advanced allows a custom CRF (lower generally means better quality/larger files)
and the existing software speed preset. Compression requires FFmpeg with libx264.
Re-encoding is lossy and takes time; MP4 is a container, not a size guarantee.
Already compressed sources may produce larger output. Existing cancellation,
source checks, HDR-to-SDR conversion notices, private staging and confirmed
replacement remain in force. Normal Automatic processing remains unchanged.

**Compress MP4 — software H.265** is the alternative for more efficient compression,
using libx265 and default CRF 28. It keeps the same source matching and publication
safeguards, with custom quality available in Advanced. H.264 is the compatibility
choice; H.265 software encoding is slower and its MP4 files require HEVC playback
support. CRF values are codec-specific; 28 in H.265 is not the same setting as 28
in H.264. Neither option guarantees a smaller file for every source, and explicit
H.265 never silently falls back to H.264 when libx265 is unavailable.
