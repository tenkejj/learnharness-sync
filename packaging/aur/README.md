# Arch Linux and Omarchy package recipe

`scripts/generate-aur-package target/release/bundle/appimage/LearnHarness-Sync_1.0.0_amd64.AppImage`
stamps `PKGBUILD` and `.SRCINFO` with the exact release AppImage digest and copies
the desktop entry, icon and license into this directory. Run it only after the
signed release AppImage passes the production package audit. Run
`makepkg --verifysource` here after the GitHub release assets are published.
Then `makepkg -si` installs the package through pacman.

This is a `-bin` recipe because it installs the signed upstream AppImage under
`/opt/learnharness-sync`; it does not redistribute LearnHarness itself. Arch
Linux and Omarchy use the same recipe. The installed AppImage is owned by the
package manager, so updates to an AUR installation must go through the AUR
package manager, not in-app replacement.

Keeping a recipe in this repository is separate from publishing it to the
Arch User Repository. Confirm the package name is available and the source
asset and checksum match before submitting it there.
