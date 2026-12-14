# Arch/Omarchy package recipe, v1.1.0

`scripts/generate-aur-package` stamped `PKGBUILD` and `.SRCINFO` from the signed v1.1.0 AppImage SHA-256 `9161c42e294a5ca5c4ada69d6bf8819653279dfa5893a83a5d8edc83f4a7e8b9`. Local `makepkg --verifysource` passed all four source checks, and `makepkg -f --noconfirm` built `learnharness-sync-bin-1.1.0-1-x86_64.pkg.tar.zst`. The AppImage extracted from that package had the same SHA-256. After publication, a fresh `makepkg --verifysource -f --noconfirm` in a new source directory downloaded the public GitHub release AppImage and passed all four source hashes.

The recipe remains in this repository; it is not an AUR listing.
