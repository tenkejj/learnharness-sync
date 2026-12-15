# Arch/Omarchy package recipe, v1.1.1

`scripts/generate-aur-package` stamped `PKGBUILD` and `.SRCINFO` from the signed v1.1.1 AppImage SHA-256 `24bf72a8f3cfab6af4d09cd6a691c52f3d4d085c6ebaa8f50871e700ab67de90`. Local `makepkg --verifysource` passed all four source checks, and `makepkg -f --noconfirm` built `learnharness-sync-bin-1.1.1-1-x86_64.pkg.tar.zst`. The AppImage extracted from that package had the same SHA-256. After publication, a fresh `makepkg --verifysource -f --noconfirm` in a new source directory downloaded the public GitHub release AppImage and passed all four source hashes.

The recipe remains in this repository; it is not an AUR listing.
