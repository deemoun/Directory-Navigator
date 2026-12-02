# Desktop icons and launchers

The retro DN icon is shared by macOS, Linux and Windows packages. DN remains a
terminal application; installing from Cargo does not create shortcuts, change
file associations or modify the Dock.

## macOS

macOS release archives include both the regular `dn` executable and a standalone
`DN.app`. Move the app to Applications, open it, and drag it into the Dock to keep
a launcher there. It contains its own copy of DN and opens a **new Terminal
window**, starting in your home directory. Existing terminal sessions are left
alone. The running terminal window belongs to Terminal; DN does not replace
Terminal's Dock icon or become a graphical file manager.

The app requests permission to control Terminal if macOS requires it. If denied,
allow it under System Settings → Privacy & Security → Automation and open it
again. The bundle has a local ad-hoc signature, not a Developer ID signature or
Apple notarization. Download security checks still apply; no security settings are
changed automatically.

To build the launcher locally after a locked release build:

```sh
python3 scripts/package_macos.py
```

This creates `target/macos/DN.app` and refuses to overwrite an existing bundle.
It requires macOS, Rust and Apple's command-line tools. Use `--output` to choose
another new location, `--binary` for a different verified DN executable and
`--target` for an installed macOS target. When choosing a target explicitly,
supply a DN binary built for that same target. No signing key is required. Bundle
creation does not install the app, add it to the Dock or launch Terminal.

## Linux

Debian/PPA packages install a desktop entry in `/usr/share/applications` and icons
in the `hicolor` theme. The entry starts `dn` in the desktop's terminal emulator.
It makes no change to virtual-console rendering or GPM.

Linux release tarballs contain `applications/directory-navigator.desktop` and
`icons/hicolor`. After putting `dn` on PATH, Cargo/tarball users may install these
assets under `~/.local/share/applications` and `~/.local/share/icons/hicolor`.
The corresponding source files are under `packaging/linux` and `packaging/icons`.
Desktop environments may require a menu/icon-cache refresh before showing the
entry. No default file-manager association is registered.

## Windows

MSVC builds embed the icon in `dn.exe`; Explorer and shortcuts can use it. Release
ZIP files also include `dn.ico` for manually configured shortcuts. A pinned
terminal host can retain its own icon while DN is running. No installer, Start
menu shortcut or taskbar entry is created automatically.

## Verification boundaries

Portable helper tests validate icon dimensions, Windows resources, package assets,
bundle layout, collision refusal and failure cleanup. A Windows resource-link
fixture is distinct from a complete Windows application build. Actual Dock,
desktop-menu and taskbar appearance requires checking on those desktops; packaging
success alone is not evidence of GUI or operating-system runtime coverage.
