---
title: Install PhotoWaraq
description: Download PhotoWaraq for Windows 10 or 11, macOS or Linux from waraqapps.com or GitHub, or install it with Waraq Hub.
order: 10
verified: 0.8.2
---

The easiest way is the [PhotoWaraq page on waraqapps.com](https://waraqapps.com/apps/photowaraq). You can also install it with [Waraq Hub](https://waraqapps.com/docs/waraq-launcher/guides/install-and-update-apps), which lists PhotoWaraq. For a specific build or file format, take it from the [latest release](https://github.com/storytold/photowaraq/releases/latest) on GitHub. In the file names below, `<version>` stands for the version number, for example `0.8.2`.

## Windows

PhotoWaraq needs Windows 10 or later. On Windows 7 and 8 the installer stops with "PhotoWaraq needs Windows 10 or later."

1. Open the [latest release](https://github.com/storytold/photowaraq/releases/latest).
2. Download `photowaraq-<version>-windows-x64.msi`. It fits most PCs (64-bit Intel and AMD).
3. Run the file and follow the installer.

To run without installing, download `photowaraq-<version>-windows-x64-portable.zip` instead and unzip it.

| Your PC                            | Installer                                | Portable                                          |
|------------------------------------|------------------------------------------|---------------------------------------------------|
| 64-bit Intel or AMD                | `photowaraq-<version>-windows-x64.msi`   | `photowaraq-<version>-windows-x64-portable.zip`   |
| Arm (Snapdragon and other Arm PCs) | `photowaraq-<version>-windows-arm64.msi` | `photowaraq-<version>-windows-arm64-portable.zip` |
| 32-bit                             | `photowaraq-<version>-windows-x86.msi`   | `photowaraq-<version>-windows-x86-portable.zip`   |

The installers and executables are code-signed.

## macOS

1. Download `photowaraq-<version>-macos-universal.dmg`. It works on Apple silicon and Intel Macs, and is signed and notarized by Apple.
2. Open it and drag PhotoWaraq to Applications.

## Linux

Pick one file from the release. Use `x86_64` for Intel and AMD, or `aarch64` for Arm.

| Format              | File                                         | Notes                                                                              |
|---------------------|----------------------------------------------|------------------------------------------------------------------------------------|
| AppImage            | `photowaraq-<version>-linux-x86_64.AppImage` | Runs anywhere and needs no install.                                                |
| Debian and Ubuntu   | `photowaraq-<version>-linux-x86_64.deb`      |                                                                                    |
| Fedora and openSUSE | `photowaraq-<version>-linux-x86_64.rpm`      |                                                                                    |
| Flatpak             | `photowaraq-<version>-linux-x86_64.flatpak`  | Run `flatpak install --user <file>`, then `flatpak run com.waraqapps.photowaraq`. |
| Tarball             | `photowaraq-<version>-linux-x86_64.tar.gz`   | Unpack it anywhere.                                                                |

The first time you run the AppImage, it adds its icon and menu entry under `~/.local/share`. Set `PHOTOWARAQ_NO_DESKTOP_INTEGRATION=1` to skip that. For RISC-V, take the `riscv64` file: `photowaraq-<version>-linux-riscv64.tar.gz`, `.deb` or `.rpm`. The RISC-V tarball needs glibc 2.39 or newer.

On a Wayland session, files dropped on the PhotoWaraq window do not open yet. Use **File › Open…** instead, or copy the image in your file manager and paste it with Ctrl+V. To drag and drop, start PhotoWaraq under XWayland with `WAYLAND_DISPLAY= photowaraq`. PhotoWaraq shows the right command for your install in a notice until you dismiss it.

## FreeBSD and the web

FreeBSD 15.1 or later (x86_64) has a prebuilt tarball, `photowaraq-<version>-freebsd-x86_64.tar.gz`, laid out like `/usr/local`. The web version comes as `photowaraq-web-<version>.zip`, a static site you host on any web server. It runs in a modern browser.

## Check your download

`SHA256SUMS.txt` on the release lists a checksum for every file.

## Next step

Open an image: [Open and save files](../guides/open-and-save-files.md).
