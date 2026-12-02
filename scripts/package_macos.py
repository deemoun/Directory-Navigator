#!/usr/bin/env python3
"""Build an optional, self-contained DN.app Dock launcher. No installation/signing identity required."""
import argparse
import ctypes
import errno
import os
from pathlib import Path
import platform
import plistlib
import shutil
import subprocess
import sys
import tempfile
import tomllib


def run(args):
    return subprocess.run([str(a) for a in args], check=True, capture_output=True, text=True, timeout=120)


def publish(source, destination):
    # macOS exclusive rename: never replace even an empty destination bundle.
    libc = ctypes.CDLL(None, use_errno=True)
    if libc.renamex_np(os.fsencode(source), os.fsencode(destination), 4) != 0:
        number = ctypes.get_errno()
        raise OSError(number, os.strerror(number), str(destination))


def build(root, binary, version, output, target=None):
    import release
    release.validate_version(version)
    if platform.system() != 'Darwin':
        raise ValueError('DN.app must be built on macOS with the Apple SDK installed')
    if target is not None and target not in ('aarch64-apple-darwin', 'x86_64-apple-darwin'):
        raise ValueError('Expected a macOS Rust target')
    root, binary, output = Path(root).resolve(), Path(binary), Path(output)
    if output.exists() or output.is_symlink():
        raise FileExistsError(errno.EEXIST, 'Output already exists', str(output))
    inputs = [binary, root / 'packaging/icons/dn.icns', root / 'packaging/macos/launcher.rs',
              root / 'packaging/macos/launch.applescript', root / 'LICENSE', root / 'THIRD_PARTY_NOTICES.md']
    if any(p.is_symlink() or not p.is_file() for p in inputs):
        raise ValueError('Missing or non-regular application input')
    original = binary.stat()
    result = run([binary.resolve(), '--version'])
    if result.stdout != f'Directory Navigator {version}\n' or result.stderr:
        raise ValueError('Built binary version does not match requested version')
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='.dn-app-', dir=output.parent) as temporary:
        app = Path(temporary) / 'DN.app'
        executable = app / 'Contents/MacOS'
        resources = app / 'Contents/Resources'
        executable.mkdir(parents=True)
        resources.mkdir()
        shutil.copy2(binary, executable / 'dn')
        after = binary.stat()
        if (original.st_dev, original.st_ino, original.st_size, original.st_mtime_ns) != (after.st_dev, after.st_ino, after.st_size, after.st_mtime_ns):
            raise ValueError('Release executable changed during packaging')
        command = ['rustc', '--edition=2021', '-O', root / 'packaging/macos/launcher.rs', '-o', executable / 'dn-launcher']
        if target:
            command += ['--target', target]
        run(command)
        for source in inputs[1:]:
            if source.suffix != '.rs':
                shutil.copyfile(source, resources / source.name)
        numeric_version = version.split('-')[0].split('+')[0]
        info = dict(CFBundleName='Directory Navigator', CFBundleDisplayName='Directory Navigator',
                    CFBundleIdentifier='io.github.deemoun.directory-navigator', CFBundlePackageType='APPL',
                    CFBundleExecutable='dn-launcher', CFBundleIconFile='dn.icns',
                    CFBundleVersion=numeric_version, CFBundleShortVersionString=numeric_version,
                    NSAppleEventsUsageDescription='Open Directory Navigator in a new Terminal window.',
                    NSHighResolutionCapable=True)
        (app / 'Contents/Info.plist').write_bytes(plistlib.dumps(info))
        run(['/usr/bin/osacompile', '-o', Path(temporary) / 'check.scpt', resources / 'launch.applescript'])
        run(['/usr/bin/codesign', '--force', '--deep', '--sign', '-', '--timestamp=none', app])
        run(['/usr/bin/codesign', '--verify', '--deep', '--strict', app])
        publish(app, output)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument('--binary', type=Path)
    parser.add_argument('--output', type=Path, default=Path('target/macos/DN.app'))
    parser.add_argument('--target', choices=['aarch64-apple-darwin', 'x86_64-apple-darwin'])
    args = parser.parse_args()
    try:
        version = tomllib.loads((args.root / 'Cargo.toml').read_text(encoding='utf-8'))['package']['version']
        build(args.root, args.binary or args.root / 'target/release/dn', version, args.output, args.target)
        print(args.output.resolve())
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        if isinstance(error, subprocess.CalledProcessError) and error.stderr:
            print(error.stderr[-8192:], file=sys.stderr)
        parser.exit(1, f'macOS packaging error: {error}\n')


if __name__ == '__main__':
    main()
