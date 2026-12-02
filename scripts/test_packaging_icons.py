"""Portable checks for checked-in icons, platform packaging and safe Dock launch arguments."""
import os
from pathlib import Path
import plistlib
import struct
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import generate_icons
import package_macos

ROOT = Path(__file__).resolve().parents[1]


class IconTests(unittest.TestCase):
    def test_windows_resource_matches_every_ico_image(self):
        ico = (ROOT / 'packaging/icons/dn.ico').read_bytes()
        resource = (ROOT / 'packaging/icons/dn.res').read_bytes()
        self.assertEqual(resource, generate_icons.windows_resource(ico))
        count = struct.unpack_from('<H', ico, 4)[0]
        self.assertEqual(count, 6)
        offset, records = 0, []
        while offset < len(resource):
            length, header = struct.unpack_from('<II', resource, offset)
            self.assertEqual(header, 32)
            kind = struct.unpack_from('<H', resource, offset + 10)[0]
            records.append((kind, resource[offset + header:offset + header + length]))
            offset = (offset + header + length + 3) & ~3
        self.assertEqual([kind for kind, _ in records], [0] + [3] * count + [14])
        for i in range(count):
            length, start = struct.unpack_from('<II', ico, 6 + i * 16 + 8)
            self.assertEqual(records[i + 1][1], ico[start:start + length])
        self.assertEqual(struct.unpack_from('<H', records[-1][1], 4)[0], count)
        broken = bytearray(ico)
        struct.pack_into('<I', broken, 18, len(ico) + 1)
        with self.assertRaises(ValueError):
            generate_icons.windows_resource(broken)

    def test_png_dimensions_and_desktop_entry(self):
        for size in generate_icons.SIZES:
            data = (ROOT / f'packaging/icons/hicolor/{size}x{size}/apps/directory-navigator.png').read_bytes()
            self.assertEqual(data[:8], b'\x89PNG\r\n\x1a\n')
            self.assertEqual(struct.unpack_from('>II', data, 16), (size, size))
        data = (ROOT / 'packaging/icons/dn.icns').read_bytes()
        self.assertEqual(data[:4], b'icns')
        self.assertEqual(struct.unpack_from('>I', data, 4)[0], len(data))
        desktop = (ROOT / 'packaging/linux/directory-navigator.desktop').read_text(encoding="utf-8")
        for line in ['Exec=dn', 'TryExec=dn', 'Terminal=true', 'Icon=directory-navigator']:
            self.assertIn(line, desktop.splitlines())
        self.assertNotIn('MimeType=', desktop)

    def test_resource_linking_is_binary_only_and_msvc_only(self):
        source = (ROOT / 'build.rs').read_text(encoding="utf-8")
        self.assertIn('target.ends_with("windows-msvc")', source)
        self.assertIn('cargo:rustc-link-arg-bin=dn=', source)
        self.assertNotIn('cargo:rustc-link-arg=', source)

    def test_bundle_refuses_existing_output_and_cleans_failed_staging(self):
        with tempfile.TemporaryDirectory(prefix='dn-app-test-') as temp:
            output = Path(temp) / 'DN.app'
            binary = Path(temp) / 'dn'
            binary.write_bytes(b'fixture')
            binary.chmod(0o755)
            result = subprocess.CompletedProcess([], 0, 'Directory Navigator 1.2.3\n', '')
            with patch('package_macos.platform.system', return_value='Darwin'), patch('package_macos.run', return_value=result):
                output.mkdir()
                with self.assertRaises(FileExistsError):
                    package_macos.build(ROOT, binary, '1.2.3', output)
                output.rmdir()
                with patch('package_macos.run', side_effect=[result, OSError('compiler unavailable')]):
                    with self.assertRaises(OSError):
                        package_macos.build(ROOT, binary, '1.2.3', output)
                self.assertEqual({p.name for p in Path(temp).iterdir()}, {'dn'})

    def test_bundle_structure_and_literal_compiler_arguments(self):
        with tempfile.TemporaryDirectory(prefix='dn-app-test-') as temp:
            output = Path(temp) / 'DN Ёжик.app'
            binary = Path(temp) / "dn ' $()"
            binary.write_bytes(b'fixture')
            binary.chmod(0o755)
            commands = []

            def run(args):
                commands.append(args)
                if args[0] == 'rustc':
                    executable = Path(args[args.index('-o') + 1])
                    executable.write_bytes(b'launcher')
                    executable.chmod(0o755)
                return subprocess.CompletedProcess(args, 0, 'Directory Navigator 1.2.3\n', '')

            with patch('package_macos.platform.system', return_value='Darwin'), patch('package_macos.run', side_effect=run), patch('package_macos.publish', side_effect=lambda src, dst: os.rename(src, dst)):
                package_macos.build(ROOT, binary, '1.2.3', output, 'aarch64-apple-darwin')
            plist = plistlib.loads((output / 'Contents/Info.plist').read_bytes())
            self.assertEqual(plist['CFBundleIconFile'], 'dn.icns')
            self.assertEqual(plist['CFBundleExecutable'], 'dn-launcher')
            self.assertEqual(plist['CFBundleVersion'], '1.2.3')
            self.assertEqual((output / 'Contents/MacOS/dn').read_bytes(), b'fixture')
            self.assertEqual(commands[0], [binary.resolve(), '--version'])
            self.assertTrue((output / 'Contents/Resources/dn.icns').is_file())
            self.assertTrue((output / 'Contents/Resources/launch.applescript').is_file())
            self.assertEqual(commands[-1][:4], ['/usr/bin/codesign', '--verify', '--deep', '--strict'])

    def test_terminal_launcher_does_not_reuse_active_shell_or_interpolate_paths(self):
        script = (ROOT / 'packaging/macos/launch.applescript').read_text(encoding="utf-8")
        self.assertIn('quoted form of binaryPath', script)
        self.assertIn('quoted form of homePath', script)
        self.assertIn('do script commandText\n', script)
        self.assertNotIn('in front window', script)
        self.assertIn('-1743', script)
        self.assertNotIn('sudo', script)


if __name__ == '__main__':
    unittest.main()
