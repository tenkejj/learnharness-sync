"""Exercise the private X11 window controller with synthetic windows on Hyprland."""
import json
import os
from pathlib import Path
import secrets
import subprocess
import tempfile
import time


ROOT = Path(__file__).resolve().parents[1]


def until(probe, seconds=15):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        result = probe()
        if result:
            return result
        time.sleep(0.1)
    raise TimeoutError("Managed window resize timed out")


def main():
    if not os.environ.get("HYPRLAND_INSTANCE_SIGNATURE"):
        raise SystemExit("Run this focused regression from an Omarchy/Hyprland session")
    with tempfile.TemporaryDirectory(prefix="managed-window-", dir=ROOT / "build") as tmp_name:
        tmp = Path(tmp_name)
        fixture = tmp / "window-size"
        subprocess.run(["cc", "-Wall", "-Wextra", "-Werror", str(ROOT / "tests/learnharness/window-size.c"),
                        "-lX11", "-o", str(fixture)], check=True)
        processes = []
        try:
            number = next(n for n in range(140, 240) if not Path(f"/tmp/.X11-unix/X{n}").exists())
            auth = tmp / "display.auth"
            auth.touch(mode=0o600)
            subprocess.run(["xauth", "-q", "-f", str(auth), "add", f":{number}", ".", secrets.token_hex(16)], check=True)
            auth.chmod(0o400)
            env = {**os.environ, "DISPLAY": f":{number}", "XAUTHORITY": str(auth)}
            xwayland = subprocess.Popen(["Xwayland", f":{number}", "-geometry", "1120x760", "-decorate", "-hidpi",
                                        "-noreset", "-nolisten", "tcp", "-auth", str(auth)],
                                       stdout=(tmp / "xwayland.log").open("w"), stderr=subprocess.STDOUT)
            processes.append(xwayland)
            until(lambda: Path(f"/tmp/.X11-unix/X{number}").is_socket())
            ready = tmp / "controller.ready"
            controller = subprocess.Popen([str(ROOT / "target/debug/learnharness-sync"),
                                           "--managed-window-controller", str(ready)], env=env,
                                          stdout=(tmp / "controller.log").open("w"), stderr=subprocess.STDOUT)
            processes.append(controller)
            until(ready.exists)
            fixture_process = subprocess.Popen([str(fixture)], env=env, text=True, stdout=subprocess.PIPE)
            processes.append(fixture_process)
            main_id, dialog_id = fixture_process.stdout.readline().split()

            def sizes():
                result = subprocess.check_output([fixture, "inspect", main_id, dialog_id], env=env, text=True)
                return tuple(map(int, result.split()))

            until(lambda: (value if (value := sizes())[2:6] == (0, 0, *value[:2]) else None))
            initial = sizes()
            assert initial[8:] == (200, 120), initial

            def address():
                clients = json.loads(subprocess.check_output(["hyprctl", "clients", "-j"], text=True))
                matches = [row["address"] for row in clients if row.get("pid") == xwayland.pid]
                if len(matches) > 1:
                    raise AssertionError("More than one private display surface")
                return matches[0] if matches else None

            target = until(address)
            subprocess.run(["hyprctl", "dispatch", f"hl.dsp.window.float({{ action = 'on', window = 'address:{target}' }})"],
                           check=True, stdout=subprocess.DEVNULL)
            subprocess.run(["hyprctl", "dispatch", f"hl.dsp.window.resize({{ x = 1360, y = 880, relative = false, window = 'address:{target}' }})"],
                           check=True, stdout=subprocess.DEVNULL)
            resized = until(lambda: (value if (value := sizes())[:2] != initial[:2] and
                                    value[2:6] == (0, 0, *value[:2]) else None))
            assert resized[8:] == (200, 120), resized
            subprocess.run(["hyprctl", "dispatch", f"hl.dsp.window.fullscreen({{ mode = 'maximized', action = 'set', window = 'address:{target}' }})"], check=True,
                           stdout=subprocess.DEVNULL)
            maximized = until(lambda: (value if (value := sizes())[:2] != resized[:2] and
                                      value[2:6] == (0, 0, *value[:2]) else None))
            assert maximized[8:] == (200, 120), maximized
            print(f"Root and LearnHarness matched: {initial[:2]} -> {resized[:2]} -> {maximized[:2]}; dialog stayed 200x120")
        finally:
            for process in reversed(processes):
                process.terminate()
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=5)


if __name__ == "__main__":
    main()
