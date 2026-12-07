#!/usr/bin/env python3
"""Preview DN build cleanup; --apply sends outputs to macOS Trash, never deletes them.

Keep target/release/dn in place. Everything outside target/ stays unchanged.
Stop Cargo, tests and packaging jobs first. Empty Trash manually to recover space.
Python 3.11+; application uses the native macOS file-manager Trash API only.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile
import tomllib
import uuid


BINARY = "dn.exe" if sys.platform == "win32" else "dn"
PREFIX = "DN-build-cleanup-"
RECEIPT = "cleanup-receipt.json"


def identity(path):
    item = path.lstat()
    return item.st_dev, item.st_ino, item.st_mode


def fingerprint(path):
    before = path.lstat()
    if not stat.S_ISREG(before.st_mode):
        raise ValueError(f"Expected a regular, non-symlink executable: {path}")
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
        opened = os.fstat(stream.fileno())
    after = path.lstat()
    signature = lambda s: (s.st_dev, s.st_ino, s.st_size, s.st_mtime_ns, s.st_mode)
    if signature(before) != signature(opened) or signature(before) != signature(after):
        raise ValueError("DN executable changed while checking it")
    return digest, stat.S_IMODE(after.st_mode)


def plan(root):
    root = root.resolve(strict=True)
    manifest = tomllib.loads((root / "Cargo.toml").read_text())
    if manifest.get("package", {}).get("name") != "directory-navigator":
        raise ValueError("Choose a Directory Navigator checkout, not an arbitrary folder")
    target, release = root / "target", root / "target/release"
    for path in (target, release):
        if path.is_symlink() or not path.is_dir() or os.path.ismount(path):
            raise ValueError(f"Expected an ordinary directory inside the checkout: {path}")
    keep = release / BINARY
    saved = fingerprint(keep)
    candidates = sorted((p for p in target.iterdir() if p.name != "release"))
    candidates += sorted(p for p in release.iterdir() if p.name != BINARY)
    if any(p.name.startswith(PREFIX) for p in candidates):
        raise ValueError("An earlier cleanup bundle remains in target/. Review it before retrying")
    if any(p.relative_to(target) == Path(RECEIPT) for p in candidates):
        raise ValueError("target/ already contains a cleanup receipt; review it before retrying")
    if any(os.path.ismount(p) for p in candidates):
        raise ValueError("A cleanup candidate is a mounted volume; refusing to move it")
    if (root / ".git").exists():
        tracked = subprocess.run(
            ["git", "-C", str(root), "ls-files", "-z", "--", "target"],
            check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=15,
        ).stdout
        if tracked:
            raise ValueError("target/ contains tracked files; cleanup refused")
    return {
        "root": root, "target": target, "release": release, "keep": keep,
        "fingerprint": saved, "parents": [(p, identity(p)) for p in (target, release)],
        "candidates": [(p, identity(p)) for p in candidates],
    }


def validate(snapshot):
    for path, expected in snapshot["parents"] + snapshot["candidates"]:
        if identity(path) != expected:
            raise ValueError(f"Cleanup path changed; nothing else will be moved: {path}")
    if fingerprint(snapshot["keep"]) != snapshot["fingerprint"]:
        raise ValueError("DN executable changed; cleanup refused")


def version(path):
    result = subprocess.run([str(path), "--version"], check=True, capture_output=True,
                            text=True, timeout=15).stdout.strip()
    if not result.startswith("Directory Navigator "):
        raise ValueError("The preserved executable is not DN")
    return result


def check_idle(root):
    """Conservative process snapshot; never print captured command arguments."""
    processes = subprocess.run(["/bin/ps", "-axo", "pid=,ucomm=,args="], check=True,
                               capture_output=True, text=True, timeout=15).stdout
    for line in processes.splitlines():
        fields = line.strip().split(None, 2)
        if len(fields) < 2:
            continue
        pid, command = fields[:2]
        arguments = fields[2] if len(fields) == 3 else ""
        name = Path(command).name
        build = name in {"cargo", "rustc", "rustdoc"}
        target_job = str(root / "target") + "/" in line
        kept_dn = name == "dn" and arguments.startswith(str(root / "target/release/dn"))
        packaging = name.startswith("python") and str(root / "scripts") in arguments and any(
            tool in arguments for tool in ("package_deb.py", "package_ppa.py", "package_macos.py", "release.py")
        )
        if build or packaging or (target_job and not kept_dn):
            raise ValueError(f"Stop build/test/packaging process {pid} before cleanup")


def trash_macos(path):
    if sys.platform != "darwin":
        raise ValueError("Applying cleanup currently requires macOS native Trash")
    # CoreServices' documented C API avoids scripting bridges/automation grants.
    # Isolate it in a child so a native failure never repeats a move implicitly.
    # SDK Files.h specifies malloc/free ownership of the returned UTF-8 path.
    worker = r'''
import ctypes, json, os, sys
services = ctypes.CDLL('/System/Library/Frameworks/CoreServices.framework/CoreServices')
move = services.FSPathMoveObjectToTrashSync
move.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p), ctypes.c_uint32]
move.restype = ctypes.c_int32
libc = ctypes.CDLL('/usr/lib/libSystem.B.dylib')
libc.free.argtypes = [ctypes.c_void_p]
libc.free.restype = None
destination = ctypes.c_void_p()
try:
    # kFSFileOperationDoNotMoveAcrossVolumes: refuse copying across volumes.
    status = move(os.fsencode(sys.argv[1]), ctypes.byref(destination), 0x04)
    if status != 0:
        raise OSError('macOS Trash returned OSStatus ' + str(status))
    if not destination.value:
        raise RuntimeError('Trash returned no destination; check before retrying')
    print(json.dumps({'path': os.fsdecode(ctypes.string_at(destination.value))}))
finally:
    if destination.value:
        libc.free(destination)
'''
    try:
        result = subprocess.run([sys.executable, "-c", worker, str(path)],
                                check=True, capture_output=True, text=True, timeout=60)
    except subprocess.CalledProcessError as error:
        raise OSError(f"macOS Trash failed: {(error.stderr or str(error))[-2048:]}") from error
    destination = json.loads(result.stdout).get("path")
    if not isinstance(destination, str) or not Path(destination).is_absolute():
        raise ValueError("Trash returned no absolute destination; check before retrying")
    return Path(destination)


def apply(snapshot, trash=trash_macos, verify=version, idle=check_idle):
    validate(snapshot)
    root, keep, target = (snapshot[key] for key in ("root", "keep", "target"))
    idle(root)
    original_version = verify(keep)
    if not snapshot["candidates"]:
        return None, original_version
    backup_dir = Path(tempfile.mkdtemp(prefix="dn-cleanup-backup-"))
    backup = backup_dir / BINARY
    stage = None
    moved = []
    try:
        shutil.copy2(keep, backup)
        if fingerprint(backup) != snapshot["fingerprint"]:
            raise ValueError("DN backup verification failed")
        validate(snapshot)
        name = PREFIX + datetime.now(timezone.utc).astimezone().strftime("%Y%m%d-%H%M%S-") + uuid.uuid4().hex[:8]
        stage = target / name
        stage.mkdir(mode=0o700)
        (stage / "release").mkdir()
        receipt = {
            "schema": 1, "workspace": str(root), "kept_executable": str(keep.relative_to(root)),
            "kept_sha256": snapshot["fingerprint"][0], "version": original_version,
            "restore_to": str(target),
            "entries": [str(p.relative_to(target)) for p, _ in snapshot["candidates"]],
        }
        (stage / RECEIPT).write_text(json.dumps(receipt, ensure_ascii=True, indent=2) + "\n")
        for source, expected in snapshot["candidates"]:
            for parent, original in snapshot["parents"]:
                if identity(parent) != original:
                    raise ValueError("Cleanup parent changed")
            if identity(source) != expected:
                raise ValueError(f"Cleanup candidate changed: {source}")
            destination = stage / source.relative_to(target)
            source.rename(destination)
            moved.append((source, destination))
        if fingerprint(keep) != snapshot["fingerprint"]:
            raise ValueError("DN changed during staging")
        idle(root)
        trashed = trash(stage)
        if os.path.lexists(stage):
            raise ValueError("Trash did not confirm moving the bundle")
        stage = None  # Published into Trash; never attempt to restore or retry it automatically.
        if fingerprint(keep) != snapshot["fingerprint"] or verify(keep) != original_version:
            raise ValueError(f"DN verification failed; backup retained at {backup}")
        return trashed, original_version
    except BaseException:
        if stage is not None and stage.is_dir() and not stage.is_symlink():
            for original, staged in reversed(moved):
                if os.path.lexists(staged) and not os.path.lexists(original):
                    try:
                        staged.rename(original)
                    except OSError:
                        pass  # Never overwrite a concurrently recreated output.
            leftovers = [p for p in stage.iterdir() if p.name != RECEIPT and
                         (p.name != "release" or any(p.iterdir()))]
            if not leftovers:
                if (stage / "release").is_dir():
                    (stage / "release").rmdir()
                (stage / RECEIPT).unlink(missing_ok=True)
                stage.rmdir()
            else:
                print(f"Some outputs remain staged at {stage}; restore them using {RECEIPT}", file=sys.stderr)
        elif stage is not None:
            print(f"Trash outcome unconfirmed for {stage.name}; check Trash before retrying", file=sys.stderr)
        raise
    finally:
        try:
            unchanged = fingerprint(keep) == snapshot["fingerprint"]
        except (OSError, ValueError):
            unchanged = False
        if unchanged:
            shutil.rmtree(backup_dir)  # Only this invocation's verified private backup.
        else:
            print(f"DN backup retained at {backup}", file=sys.stderr)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--apply", action="store_true", help="Move generated output to macOS Trash; default is preview")
    args = parser.parse_args()
    try:
        snapshot = plan(args.root)
        print(f"Keep: {snapshot['keep']}\nSHA-256: {snapshot['fingerprint'][0]}")
        for path, _ in snapshot["candidates"]:
            print("To Trash:", path.relative_to(snapshot["root"]))
        if not args.apply:
            print("Preview only. Use --apply on macOS after stopping builds. Trash must be emptied to free space.")
            return
        if sys.platform != "darwin":
            raise ValueError("Applying cleanup currently requires macOS native Trash")
        destination, reported_version = apply(snapshot)
        print(f"Verified: {reported_version}")
        print(f"Trash bundle: {destination}" if destination else "No generated outputs to move.")
        print("Space remains occupied until you empty Trash. Future builds recreate their caches.")
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        print(f"Cleanup stopped: {error}", file=sys.stderr)
        raise SystemExit(1) from error


if __name__ == "__main__":
    main()
