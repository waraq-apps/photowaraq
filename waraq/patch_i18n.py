"""Add the PhotoWaraq rows to a waraq-i18n checkout before the build (argument: its folder)."""
import pathlib
import sys

ABOUT = "PhotoWaraq, the Waraq image editor."
# Rows for the strings this fork adds. Other languages fall back to English.
ADDED = {
    "ar": [
        ("More Waraq apps", "المزيد من برامج ورق"),
        ("AI apps such as Claude can open, edit and save documents in this window while agent access is on. Only programs on this computer can connect.", "يمكن لتطبيقات الذكاء الاصطناعي مثل Claude فتح المستندات وتعديلها وحفظها في هذه النافذة أثناء تفعيل وصول الوكلاء. لا يتصل إلا ما يعمل على هذا الحاسوب."),
        ("Off: agent access is not turned on.", "متوقف: وصول الوكلاء غير مفعّل."),
        ("About {app}", "حول {app}"),
        ("Website", "الموقع الإلكتروني"),
        ("Licence and Account…", "الترخيص والحساب…"),
        (ABOUT, "صور ورق، محرر الصور من ورق."),
    ],
}
# The old brand written in other scripts, still present in some catalogs.
SPELLINGS = [
    ("আর্টক্রাফট", "Waraq"),
    ("ক্রাফট", "Waraq"),
    ("ஆர்ட்கிராப்ட்", "Waraq"),
    ("போட்டோகிராப்ட்", "PhotoWaraq"),
]

root = pathlib.Path(sys.argv[1]) / "locales"
changed = 0
for path in sorted(root.glob("*/*.tsv")):
    text = path.read_text(encoding="utf-8")
    new = text
    for old, replacement in SPELLINGS:
        new = new.replace(old, replacement)
    if path.name == "photowaraq.tsv":
        if path.parent.name == "ar":
            # The Arabic name of the program, in every Arabic string that names it.
            new = "\n".join(
                "\t".join(p[:2] + [p[2].replace("PhotoWaraq", "صور ورق")] + p[3:]) if len(p := line.split("\t")) >= 3 else line
                for line in new.split("\n")
            )
        rows = ADDED.get(path.parent.name, [])
        if rows:
            new = new.rstrip("\n") + "\n" + "".join(f"\t{en}\t{tr}\n" for en, tr in rows)
    if new != text:
        path.write_bytes(new.encode("utf-8"))
        changed += 1

if not changed or not (root / "ar" / "photowaraq.tsv").is_file():
    sys.exit("patch_i18n: nothing changed; is this a waraq-i18n checkout?")
print(f"patch_i18n: {changed} catalogs updated")
