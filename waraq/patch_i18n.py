"""Apply the PhotoWaraq names to a craft-i18n checkout before the build (argument: its folder)."""
import pathlib
import re
import sys

ABOUT = "PhotoWaraq, the Waraq image editor. A modified version of PhotoCraft by storytold, Apache-2.0."
# Rows for the strings this fork adds. Other languages fall back to English.
ADDED = {
    "ar": [
        ("More Waraq apps", "المزيد من برامج ورق"),
        (ABOUT, "PhotoWaraq، محرر الصور من ورق. نسخة معدّلة من PhotoCraft من storytold، برخصة Apache-2.0."),
    ],
}

root = pathlib.Path(sys.argv[1]) / "locales"
changed = 0
for path in sorted(root.glob("*/*.tsv")):
    if path.name not in ("common.tsv", "photocraft.tsv"):
        continue
    text = path.read_text(encoding="utf-8")
    new = re.sub(r"PhotoCraft(?![A-Za-z])", "PhotoWaraq", text)
    new = new.replace("VectorCraft", "VectorWaraq").replace("ArtCraft Launcher", "Waraq Hub")
    if path.name == "photocraft.tsv":
        rows = ADDED.get(path.parent.name, [])
        if rows:
            new = new.rstrip("\n") + "\n" + "".join(f"\t{en}\t{tr}\n" for en, tr in rows)
    if new != text:
        path.write_bytes(new.encode("utf-8"))
        changed += 1

if not changed or not (root / "ar" / "photocraft.tsv").is_file():
    sys.exit("patch_i18n: nothing changed; is this a craft-i18n checkout?")
print(f"patch_i18n: {changed} catalogs updated")
