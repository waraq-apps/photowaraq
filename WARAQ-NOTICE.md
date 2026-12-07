# PhotoWaraq

PhotoWaraq is a modified version of [PhotoCraft](https://github.com/storytold/photocraft) 0.24.3 by
storytold, licensed under MIT OR Apache-2.0 (see `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).

Changes by Waraq:

- Name, icon and Windows version information; the program file is `PhotoWaraq.exe`.
- ArtCraft names, marks and community links removed; Help, About and Home link to <https://waraqapps.com>.
- The update check looks at <https://github.com/waraq-apps/photowaraq/releases>.
- Arabic uses IBM Plex Sans Arabic (OFL-1.1); the interface catalogs are rebranded at build time
  (`waraq/patch_i18n.py`).
- Upstream workflows replaced by `.github/workflows/build-windows.yml`.

Kept from upstream on purpose, so files and tools stay compatible: the `.pcraft` document format,
`photocraft-cli.exe`, the `PhotoCraftData` portable folder, and internal ids and crate names.

The ArtCraft name and logos are trademarks of the ArtCraft Team and are not used by PhotoWaraq.
