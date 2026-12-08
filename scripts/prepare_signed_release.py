"""Verify the signed AppImage and prepare its static updater manifest.

The manifest is written beside the release assets. Publish it at the configured
HTTPS updater endpoint only after the referenced GitHub release assets exist.
"""
import base64
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent.parent
VERSION = json.loads((ROOT / "package.json").read_text())["version"]
APPIMAGE = f"LearnHarness-Sync_{VERSION}_amd64.AppImage"
PUBLIC_KEY = json.loads((ROOT / "src-tauri" / "tauri.conf.json").read_text())["plugins"]["updater"]["pubkey"]


def signed_records(encoded):
    lines = base64.b64decode(encoded.strip(), validate=True).splitlines()
    if len(lines) != 4 or not lines[0].startswith(b"untrusted comment: ") or not lines[2].startswith(b"trusted comment: "):
        raise ValueError("Invalid updater signature format")
    return base64.b64decode(lines[1], validate=True), lines[2].removeprefix(b"trusted comment: "), base64.b64decode(lines[3], validate=True)


def verify_ed25519(public, signature, data):
    # Ed25519 SubjectPublicKeyInfo prefix; OpenSSL verifies the exact byte string.
    spki = bytes.fromhex("302a300506032b6570032100") + public
    with tempfile.TemporaryDirectory() as temporary:
        stage = Path(temporary)
        (stage / "key.der").write_bytes(spki)
        (stage / "signature").write_bytes(signature)
        (stage / "message").write_bytes(data)
        result = subprocess.run(
            ["openssl", "pkeyutl", "-verify", "-pubin", "-inkey", str(stage / "key.der"),
             "-keyform", "DER", "-rawin", "-in", str(stage / "message"), "-sigfile", str(stage / "signature")],
            capture_output=True, text=True,
        )
    if result.returncode:
        raise ValueError("Updater Ed25519 signature verification failed")


def verify_appimage(image, signature_path):
    public_lines = base64.b64decode(PUBLIC_KEY, validate=True).splitlines()
    if len(public_lines) != 2 or not public_lines[0].startswith(b"untrusted comment: "):
        raise ValueError("Invalid configured updater public key")
    public_record = base64.b64decode(public_lines[1], validate=True)
    signature_record, trusted, global_signature = signed_records(signature_path.read_text())
    if (len(public_record) != 42 or public_record[:2] != b"Ed"
            or len(signature_record) != 74 or signature_record[:2] != b"ED"
            or public_record[2:10] != signature_record[2:10]
            or len(global_signature) != 64):
        raise ValueError("Updater signature key or algorithm mismatch")
    digest = hashlib.blake2b()
    with image.open("rb") as stream:
        while chunk := stream.read(1024 * 1024):
            digest.update(chunk)
    verify_ed25519(public_record[10:], signature_record[10:], digest.digest())
    verify_ed25519(public_record[10:], global_signature, signature_record[10:] + trusted)
    if f"version:{VERSION}".encode() not in trusted.split(b"\t"):
        raise ValueError("Updater signature is not bound to this release version")
    return signature_path.read_text().strip()


def manifest_for(bundle):
    image = bundle / "appimage" / APPIMAGE
    signature_path = image.with_name(image.name + ".sig")
    if not image.is_file() or image.is_symlink() or not signature_path.is_file() or signature_path.is_symlink():
        raise ValueError("Signed release AppImage or signature is missing")
    signature = verify_appimage(image, signature_path)
    return {
        "version": VERSION,
        "notes": f"LearnHarness Sync v{VERSION}",
        "platforms": {
            "linux-x86_64": {
                "signature": signature,
                "url": f"https://github.com/tenkejj/learnharness-sync/releases/download/v{VERSION}/{APPIMAGE}",
            }
        },
    }


def main():
    if len(sys.argv) != 2:
        raise SystemExit(f"usage: {sys.argv[0]} path/to/target/release/bundle")
    bundle = Path(sys.argv[1]).resolve(strict=True)
    manifest = manifest_for(bundle)
    (bundle / "latest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"Verified signed AppImage and wrote {bundle / 'latest.json'}")


if __name__ == "__main__":
    main()
