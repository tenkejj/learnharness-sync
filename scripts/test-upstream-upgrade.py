#!/usr/bin/env python3
"""Disposable 0.7.0 to 0.8.0 managed profile migration and rollback check."""
import json
from pathlib import Path
import runpy
import shutil
import sys
import tempfile


def main():
    repo = Path(__file__).resolve().parents[1]
    binary = Path(sys.argv[1]).resolve(strict=True)
    matrix = json.loads((repo / "support/learnharness-builds.json").read_text())
    root = Path(tempfile.mkdtemp(prefix="upstream-upgrade-", dir=repo / "build"))
    home, data, store = (root / part for part in ("home", "data", "store"))
    for path in (home, data, store):
        path.mkdir(mode=0o700)
    pinned = data / "io.github.tenkejj.learnharness-sync/managed/pinned-images"
    pinned.mkdir(parents=True, mode=0o700)
    pinned.parent.chmod(0o700)
    for version in ("0.7.0", "0.8.0"):
        row = next(item for item in matrix["builds"] if item["version"] == version)
        source = repo / f"build/qualification/learnharness-{row['release_key']}/{row['filename']}"
        target = pinned / f"{row['sha256']}.AppImage"
        shutil.copyfile(source, target)
        target.chmod(0o700)
    (pinned.parent / "selected-version").write_text("0.7.0\n")
    sys.argv = [str(repo / "scripts/test-packaged-managed-roundtrip.py"), str(binary), "0.7.0"]
    helpers = runpy.run_path(sys.argv[0])
    peer_type = helpers["Peer"]
    peer = peer_type("upgrade", home, data, store)
    try:
        peer.request("__qa_populate_profile", timeout=240)
        before = peer.request("managed_snapshot")
        assert before["files"] > 0, before
        result = peer.request("managed_upgrade", {"confirmed": True}, timeout=240)
        assert result["selected"] == "0.8.0" and result["source_retained"]
        after = peer.request("managed_snapshot")
        assert after["manifest"] == before["manifest"] and after["bytes"] == before["bytes"]
        assert peer.request("managed_status") == "awaiting-readback"
        assert peer.request("managed_recover", {"confirmed": True}) == "recovered"
        assert peer.request("managed_status") == "saved"
        status = peer.request("managed_rollback", {"confirmed": True})
        assert status["selected"] == "0.7.0"
        restored = peer.request("managed_snapshot")
        assert restored == before
        # A previous interrupted switch must restore the last working build.
        marker = pinned.parent / "pending-upgrade"
        marker.write_text("0.7.0 0.8.0\n")
        (pinned.parent / "selected-version").write_text("0.8.0\n")
        status = peer.request("managed_compatibility")
        assert status["selected"] == "0.7.0"
        assert not marker.exists()
        # A byte-identical retained destination can be selected again.
        result = peer.request("managed_upgrade", {"confirmed": True}, timeout=240)
        assert result["selected"] == "0.8.0"
        assert peer.request("managed_snapshot")["manifest"] == before["manifest"]
        assert helpers["launch_and_close"](binary, peer.env, repo / "build/managed-close-window", expect_verified=True, peer=peer) == "verified"
        assert peer.request("managed_snapshot")["manifest"] == before["manifest"]
        print("Disposable migration, application readback, rollback, crash recovery and retry passed.")
    finally:
        peer.stop()
        print(f"Disposable Btrfs vault retained for mapped-UID cleanup: {root}")


if __name__ == "__main__":
    main()
