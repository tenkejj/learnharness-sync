"""Publish only authorized, verified v1 platform artifacts. No shell use."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys
from check_release import VERSION, failures, must_be_prerelease
from prepare_signed_release import manifest_for

AUTHORIZATION = f'I AUTHORIZE LEARNHARNESS SYNC v{VERSION} PUBLIC RELEASE'
EXTENSIONS = {'.appimage': 'linux', '.deb': 'linux', '.rpm': 'linux', '.exe': 'windows', '.dmg': 'macos'}
LINUX_ASSETS = {
    f'LearnHarness-Sync_{VERSION}_amd64.AppImage',
    f'LearnHarness-Sync_{VERSION}_amd64.deb',
    f'LearnHarness-Sync-{VERSION}-1.x86_64.rpm',
}


def collect_assets(root, readiness):
    if not isinstance(readiness, dict) or set(readiness) != {'linux', 'windows', 'macos'} or any(type(x) is not bool for x in readiness.values()):
        raise ValueError('Invalid platform readiness schema')
    if readiness['linux'] is not True:
        raise ValueError('Linux native installation is not verified')
    root = Path(root)
    if root.is_symlink() or not root.is_dir():
        raise ValueError('Artifact root must be an existing regular directory')
    files, names = [], set()
    for file in sorted(root.rglob('*')):
        if file.is_symlink():
            raise ValueError('Artifact symlinks refused')
        if not file.is_file():
            continue
        if 'PRIVATE-ACCEPTANCE' in file.name.upper():
            raise ValueError('Private acceptance artifact in release directory')
        platform = EXTENSIONS.get(file.suffix.lower())
        if not platform or readiness[platform] is not True:
            continue
        # A shared Tauri bundle directory can contain prior release installers.
        # Only this exact version is eligible for publication.
        if VERSION not in file.name:
            continue
        if file.name in names:
            raise ValueError('Duplicate release asset filenames')
        names.add(file.name)
        files.append(file)
    linux_names = {file.name for file in files if EXTENSIONS[file.suffix.lower()] == 'linux'}
    if linux_names != LINUX_ASSETS:
        raise ValueError('Release needs exactly the three verified Linux installers for this version')
    return files


def verify_public_appimages(files):
    for file in files:
        if file.suffix.lower() != '.appimage':
            continue
        result = subprocess.run(
            [str(file), '--managed-acceptance-peer'],
            env={'PATH': '/usr/bin', 'HOME': '/nonexistent'},
            capture_output=True, text=True, timeout=30,
        )
        if result.returncode != 64 or 'test-only peer console is absent from production builds' not in result.stderr:
            raise ValueError(f'AppImage does not prove the private acceptance console is absent: {file.name}')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--authorization', required=True)
    parser.add_argument('--artifacts', type=Path, required=True)
    args = parser.parse_args()
    if args.authorization != AUTHORIZATION:
        raise SystemExit('Explicit v1 publication authorization required')
    root = Path(__file__).resolve().parent.parent
    subprocess.run([sys.executable, str(root / 'scripts/check_release.py')], check=True)
    gates = json.loads((root / '.github/release-gates.json').read_text())
    if failures(gates):
        raise ValueError('Required v1 release gates have not passed')
    prerelease = must_be_prerelease(gates)
    readiness = json.loads((root / '.github/platform-readiness.json').read_text())
    files = collect_assets(args.artifacts, readiness)
    verify_public_appimages(files)
    manifest = args.artifacts / 'latest.json'
    signature = args.artifacts / 'appimage' / (f'LearnHarness-Sync_{VERSION}_amd64.AppImage.sig')
    if manifest.is_symlink() or signature.is_symlink():
        raise ValueError('Release signature or manifest symlink refused')
    if json.loads(manifest.read_text()) != manifest_for(args.artifacts):
        raise ValueError('Release updater manifest does not match signed AppImage')
    checksums = args.artifacts / 'SHA256SUMS'
    all_files = [*files, signature, manifest]
    checksums.write_text(''.join(hashlib.sha256(file.read_bytes()).hexdigest()+'  '+file.name+'\n' for file in all_files))
    subprocess.run(['gh','release','create','v'+VERSION,'--repo','tenkejj/learnharness-sync',
                    *(['--prerelease'] if prerelease else []),'--verify-tag',
                    '--title','LearnHarness Sync v'+VERSION,'--notes-file',str(root/'docs/RELEASE_NOTES.md'),
                    *map(str,all_files),str(checksums)],check=True)

if __name__ == '__main__':
    main()
