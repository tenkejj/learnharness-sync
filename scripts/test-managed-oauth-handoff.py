"""Exercise the packaged isolated OAuth opener and host relay with disposable state."""

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
from urllib.parse import urlencode


ROOT = Path(__file__).resolve().parents[1]


def authorization_url():
    query = urlencode({
        "client_id": "synthetic_test_client",
        "response_type": "code",
        "redirect_uri": "http://127.0.0.1:41234/auth/callback",
        "scope": "openid profile email offline_access resource.invoke chatgpt.tokens.use.direct",
        "resource": "https://api.openai.com/v1",
        "state": "s" * 43,
        "nonce": "n" * 43,
        "code_challenge_method": "S256",
        "code_challenge": "c" * 43,
    })
    return "https://auth.openai.com/api/accounts/authorize?" + query


def until(probe, seconds=90):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        value = probe()
        if value:
            return value
        time.sleep(.1)
    raise RuntimeError("Timed out waiting for packaged managed session")


def descendants(pid):
    try:
        children = Path(f"/proc/{pid}/task/{pid}/children").read_text().split()
    except (FileNotFoundError, PermissionError):
        return
    for child in map(int, children):
        yield child
        yield from descendants(child)


def display_directory(process):
    for pid in descendants(process.pid):
        try:
            if Path(f"/proc/{pid}/comm").read_text().strip() == "Xwayland":
                candidate = Path(f"/proc/{pid}/cwd").resolve(strict=True)
                if (candidate / "browser-request").is_fifo():
                    return candidate
        except (FileNotFoundError, PermissionError):
            pass
    if process.poll() is not None:
        raise RuntimeError("Packaged managed launcher exited before browser bridge started")


def isolated_open(display, target):
    # The same mapped UID 1 and bind mounts used by worker.sh's app child.
    return subprocess.run([
        "unshare", "--user", "--map-auto", "--map-root-user", "--mount", "--propagation", "private",
        "bwrap", "--unshare-pid", "--clearenv", "--ro-bind", "/usr", "/usr",
        "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib", "/lib64", "--symlink", "usr/bin", "/bin",
        "--proc", "/proc", "--dev", "/dev",
        "--ro-bind", str(display / "browser-bin"), "/browser-bin",
        "--bind", str(display / "browser-request"), "/browser-request",
        "--bind", str(display / "browser-response"), "/browser-response",
        "--bind", str(display / "browser-lock"), "/browser-lock",
        "--setenv", "PATH", "/browser-bin:/usr/bin",
        "setpriv", "--reuid=1", "--regid=1", "--clear-groups", "/browser-bin/xdg-open", target,
    ], capture_output=True, text=True, timeout=35)


def main(package, image, host_refusal=False):
    fixture = Path(tempfile.mkdtemp(prefix="managed-oauth-", dir=ROOT / "build"))
    home, data = fixture / "home", fixture / "data"
    home.mkdir(mode=0o700)
    data.mkdir(mode=0o700)
    apps = data / "applications"
    apps.mkdir()
    config = home / ".config"
    config.mkdir()
    received = fixture / "opened-url"
    handler = fixture / "record-browser"
    handler.write_text(f'#!/bin/sh\nprintf "%s\\n" "$1" > "{received}"\n')
    handler.chmod(0o700)
    desktop = apps / "synthetic-browser.desktop"
    desktop.write_text(f"[Desktop Entry]\nType=Application\nName=Synthetic browser\nExec={handler} %u\nMimeType=x-scheme-handler/https;\n")
    (config / "mimeapps.list").write_text("[Default Applications]\nx-scheme-handler/https=synthetic-browser.desktop\n")
    catalog = json.loads((ROOT / "support/learnharness-builds.json").read_text())
    build = next(row for row in catalog["builds"] if row["version"] == "0.8.0")
    pinned_dir = data / "io.github.tenkejj.learnharness-sync/managed/pinned-images"
    pinned_dir.mkdir(parents=True, mode=0o700)
    pinned_dir.parent.chmod(0o700)
    pinned = pinned_dir / f"{build['sha256']}.AppImage"
    shutil.copy2(image, pinned)
    pinned.chmod(0o700)
    (pinned_dir.parent / "selected-version").write_text("0.8.0\n")
    env = {"HOME": str(home), "XDG_DATA_HOME": str(data), "XDG_RUNTIME_DIR": os.environ["XDG_RUNTIME_DIR"],
           "WAYLAND_DISPLAY": os.environ["WAYLAND_DISPLAY"], "PATH": "/usr/bin", "LANG": "C.UTF-8",
           "XDG_CURRENT_DESKTOP": os.environ.get("XDG_CURRENT_DESKTOP", "Hyprland"),
           "DBUS_SESSION_BUS_ADDRESS": os.environ.get("DBUS_SESSION_BUS_ADDRESS", ""),
           "LEARNHARNESS_SYNC_MANAGED_QA_LOG": "1"}
    with (fixture / "stdout").open("w") as stdout, (fixture / "stderr").open("w") as stderr:
        process = subprocess.Popen([package, "--managed-launch"], env=env, stdout=stdout, stderr=stderr)
        try:
            display = until(lambda: display_directory(process))
            target = authorization_url()
            result = isolated_open(display, target)
            assert result.returncode == 0, result.stderr
            assert until(lambda: received.read_text().strip() if received.exists() else None) == target
            print("Packaged isolated opener reached disposable host HTTPS handler", flush=True)

            blocked = isolated_open(display, target.replace("auth.openai.com", "invalid.example"))
            assert blocked.returncode != 0 and "unexpected authorization request" in blocked.stderr
            assert target not in blocked.stderr and received.read_text().strip() == target
            print("Unexpected origin refused without leaking the request", flush=True)

            if host_refusal:
                # Bypass the inner opener to verify the host guard independently.
                with (display / "browser-request").open("w") as request:
                    request.write("https://invalid.example/authorize\n")
                with (display / "browser-response").open("r") as response:
                    assert response.readline().strip() == "failed"
                assert until(lambda: (display / "browser-error").exists())
                assert received.read_text().strip() == target
                print("Host relay refused an unexpected request without opening a browser", flush=True)

            number = (display / "display").read_text().strip()
            close_env = {**env, "DISPLAY": ":" + number, "XAUTHORITY": str(display / "display.auth")}
            closer = ROOT / "build/managed-close-window"
            until(lambda: subprocess.run([closer, "--ready"], env=close_env,
                                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode == 0)
            subprocess.run([closer], env=close_env, check=True)
            code = process.wait(timeout=45)
            if host_refusal:
                assert code != 0
                diagnostic = (fixture / "stderr").read_text().strip().splitlines()[-1]
                assert "Update LearnHarness Sync" in diagnostic and target not in diagnostic, diagnostic
                print("Packaged launcher surfaced a sanitized actionable error after clean close", flush=True)
            else:
                assert code == 0, (code, (fixture / "stderr").read_text()[-500:])
                assert (fixture / "stdout").read_text().strip().splitlines()[-1] == "saved"
                print("Packaged managed session saved after browser handoff and clean close", flush=True)
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
    print("Disposable fixture:", fixture)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("package", type=Path)
    parser.add_argument("image", type=Path)
    parser.add_argument("--host-refusal", action="store_true")
    args = parser.parse_args()
    main(args.package.resolve(), args.image.resolve(), args.host_refusal)
