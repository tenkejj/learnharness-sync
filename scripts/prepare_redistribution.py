"""Build reproducible third-party notices for the Linux installers.

Run on the packaging host after npm ci and cargo fetch. This intentionally
includes the entire locked Rust graph and installed npm tree, which is more
conservative than trying to infer link-time reachability.
"""
import gzip
import io
import json
from pathlib import Path
import re
import subprocess
import tarfile
from urllib.parse import quote

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "packaging" / "third-party"
INVENTORY = ROOT / "docs/evidence/linux-candidate-elf-inventory.json"


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True)


def license_files(directory):
    if not directory.is_dir():
        return []
    return sorted(p for p in directory.iterdir()
                  if p.is_file() and p.name.lower().startswith(("license", "copying", "notice")))


def add_file(archive, name, data):
    info = tarfile.TarInfo(name)
    info.size = len(data)
    info.mode = 0o644
    info.mtime = 0
    archive.addfile(info, io.BytesIO(data))


def main():
    cargo = json.loads(command("cargo", "metadata", "--locked", "--format-version", "1"))
    rust = []
    sources = []
    for package in sorted(cargo["packages"], key=lambda p: (p["name"], p["version"])):
        if package["source"] is None:
            continue
        name, version = package["name"], package["version"]
        directory = Path(package["manifest_path"]).parent
        files = license_files(directory)
        if not package.get("license") and not package.get("license_file"):
            raise SystemExit(f"Rust package lacks license metadata: {name} {version}")
        rust.append({"name": name, "version": version, "license": package.get("license"),
                     "source": f"https://crates.io/api/v1/crates/{name}/{version}/download",
                     "license_files": [f"rust/{name}-{version}/{p.name}" for p in files]})
        sources.extend((f"rust/{name}-{version}/{p.name}", p.read_bytes()) for p in files)
        if "MPL" in (package.get("license") or ""):
            crate = Path.home() / ".cargo/registry/cache/index.crates.io-1949cf8c6b5b557f" / f"{name}-{version}.crate"
            if not crate.is_file():
                raise SystemExit(f"MPL source archive missing: {crate}")
            sources.append((f"source/{crate.name}", crate.read_bytes()))

    npm = []
    modules = ROOT / "node_modules"
    if not modules.is_dir():
        raise SystemExit("Run npm ci before preparing notices")
    for manifest in sorted(modules.glob("*/package.json")) + sorted(modules.glob("@*/*/package.json")):
        package = json.loads(manifest.read_text())
        name, version = package.get("name"), package.get("version")
        if not name or not version:
            continue
        files = license_files(manifest.parent)
        npm.append({"name": name, "version": version, "license": package.get("license"),
                    "source": f"https://www.npmjs.com/package/{name}/v/{version}",
                    "license_files": [f"npm/{name.replace('/', '_')}-{version}/{p.name}" for p in files]})
        sources.extend((f"npm/{name.replace('/', '_')}-{version}/{p.name}", p.read_bytes()) for p in files)

    inventory = json.loads(INVENTORY.read_text())
    native = {}
    unmatched = []
    for entry in inventory["elf_files"]:
        matches = entry["host_matches"]
        if not matches:
            if entry["path"] not in ("AppRun.wrapped", "usr/bin/learnharness-sync"):
                unmatched.append(entry["path"])
            continue
        for match in matches:
            native[(match["package"], match["version"])] = match["licenses"]
    if unmatched:
        raise SystemExit("Unattributed AppImage ELF files: " + ", ".join(unmatched))
    native_rows = []
    for (name, version), licenses in sorted(native.items()):
        info = command("pacman", "-Qi", name)
        fields = {key.strip(): value.strip() for key, value in
                  (line.split(":", 1) for line in info.splitlines() if ":" in line)}
        installed = fields.get("Version", "").strip()
        if installed != version:
            raise SystemExit(f"AppImage library version drift: {name} {version} != {installed}")
        directory = Path("/usr/share/licenses") / name
        files = sorted(p for p in directory.rglob("*") if p.is_file()) if directory.is_dir() else []
        native_rows.append({"name": name, "version": version, "licenses": licenses,
                            "source_project": fields.get("URL", "").strip(),
                            "arch_recipe": f"https://gitlab.archlinux.org/archlinux/packaging/packages/{name}/-/tree/{quote(version.split(':', 1)[-1], safe='')}",
                            "license_files": [f"native/{name}/{p.relative_to(directory)}" for p in files]})
        sources.extend((f"native/{name}/{p.relative_to(directory)}", p.read_bytes()) for p in files)

    expressions = [p.get("license") or "" for p in rust + npm]
    expressions += [license for p in native_rows for license in p["licenses"]]
    identifiers = set()
    for expression in expressions:
        identifiers.update(re.findall(r"[A-Za-z][A-Za-z0-9.+-]*", expression))
    spdx = Path("/usr/share/licenses/spdx")
    for identifier in sorted(identifiers - {"AND", "OR", "WITH"}):
        path = spdx / f"{identifier}.txt"
        if path.is_file():
            sources.append((f"spdx/{path.name}", path.read_bytes()))
    runtime = [
        {"name": "AppImage type2-runtime", "version": "fedfad5", "license": "MIT with bundled dependency notices",
         "source": "https://github.com/AppImage/type2-runtime/tree/fedfad5",
         "license_file": "runtime/type2-runtime-LICENSE.txt"},
        {"name": "AppImageKit AppRun", "version": "Tauri AppRun-old", "license": "MIT",
         "source": "https://github.com/AppImage/AppImageKit",
         "license_file": "runtime/AppImageKit-LICENSE.txt"},
    ]
    for row in runtime:
        sources.append((row["license_file"],
                        (ROOT / "packaging/legal" / Path(row["license_file"]).name).read_bytes()))

    OUT.mkdir(parents=True, exist_ok=True)
    manifest = {"scope": "locked Rust packages, installed npm packages, matched AppImage ELF packages",
                "rust": rust, "npm": npm, "native": native_rows, "appimage_runtime": runtime}
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    lines = ["LearnHarness Sync third-party components", "",
             "Exact versions, declared licenses, source locations and included notices are in manifest.json.",
             "Native AppImage libraries are dynamically linked and can be replaced with compatible builds.",
             "The separate LearnHarness AppImage is not distributed with LearnHarness Sync.", "",
             f"Rust packages: {len(rust)}; npm packages: {len(npm)}; native packages: {len(native_rows)}."]
    (OUT / "README.txt").write_text("\n".join(lines) + "\n")
    (OUT / "SOURCE_OFFER.txt").write_bytes((ROOT / "packaging/legal/SOURCE_OFFER.txt").read_bytes())
    with (OUT / "LICENSES-and-MPL-sources.tar.gz").open("wb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0, compresslevel=9) as compressed:
            with tarfile.open(fileobj=compressed, mode="w") as archive:
                for name, data in sorted(sources):
                    add_file(archive, name, data)
    print(f"Prepared {len(rust)} Rust, {len(npm)} npm, {len(native_rows)} native package notices")


if __name__ == "__main__":
    main()
