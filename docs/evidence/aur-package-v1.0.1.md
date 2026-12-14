# Arch/Omarchy package recipe, v1.0.1

`scripts/generate-aur-package` stamped `PKGBUILD` and `.SRCINFO` from the signed v1.0.1 AppImage SHA-256 `4a4aca23def672eff44a2ab74b36bd2376c4b5d4530e0bd40e9b17d84db7959b`. A local `makepkg -f --noconfirm` passed all four source checks and created `learnharness-sync-bin-1.0.1-1-x86_64.pkg.tar.zst`. The AppImage extracted from the package had the same SHA-256. After publication, a fresh `makepkg --verifysource -f --noconfirm` downloaded the public GitHub release AppImage into a new source cache and passed all four hashes.

The recipe remains in this repository; it is not an AUR listing.
