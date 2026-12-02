# Retro DN desktop icon

`dn-master.png` is the unchanged, approved retro DN artwork: a gray beveled tile,
blocky DN lettering and a cyan compass. It was created for this project with
OpenAI image generation, inspired by the original DOS Navigator icon. Project
license: MIT; the original DOS icon is not bundled.

Checked-in PNG, ICO, ICNS and Windows RES files are technical exports. Normal
Cargo builds and release packaging require no image-conversion tools. Regenerate
with Python and Pillow in an isolated environment:

```sh
python3 -m venv /tmp/dn-icon-tools
/tmp/dn-icon-tools/bin/python -m pip install Pillow
/tmp/dn-icon-tools/bin/python scripts/generate_icons.py
```

The generator uses nearest-neighbor resizing to preserve the pixel-art style.
Linux uses the standard hicolor directory layout. The ICO contains six sizes
(16 through 256 pixels); the ICNS includes Retina representations. The RES embeds
ICO images as RT_ICON resources and their RT_GROUP_ICON directory. Windows MSVC
links the precompiled RES only into the `dn` binary, requiring no additional
resource compiler or Cargo dependencies.
