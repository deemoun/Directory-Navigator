# Cleaning generated workspace output on macOS

Preview the generated build outputs in this checkout:

```sh
python3 scripts/cleanup_workspace.py
```

Stop Cargo, tests and packaging jobs, then move those outputs to macOS Trash:

```sh
python3 scripts/cleanup_workspace.py --apply
```

The helper requires Python 3.11 or newer. Apply currently supports macOS only;
preview and private-fixture tests are portable. It preserves `target/release/dn`
in place and leaves everything outside `target/` unchanged. A missing, linked or
changed executable, linked build root, tracked target files or detected active
build/test processes stop cleanup. No elevated privileges are required in normal
use.

Outputs move into one `DN-build-cleanup-*` bundle using native macOS Trash, with a
receipt listing their original locations. The helper keeps a verified temporary
copy of DN during the operation and checks its bytes, executable permissions and
version afterward. It never falls back to permanent deletion. A failure before
Trash publication attempts to restore staged outputs, preserving concurrently
created files; any remaining staged bundle is reported for manual review.

To recover an old output, find the labelled bundle in Trash and consult
`cleanup-receipt.json`. Restore only the entries you need into the original
workspace's `target/`, checking for newer files first. Do not overwrite new build
outputs blindly. If a native Trash operation times out, check Trash and the
reported staging location before retrying.

**Moving outputs to Trash does not free their disk space.** Empty Trash manually
when you no longer need them. Future builds recreate their caches and may need
downloads. The helper does not rebuild DN or empty Trash automatically.
