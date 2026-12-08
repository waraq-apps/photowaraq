"""Collect every licence text, unchanged, into <package>/licenses (argument: that folder).

Also writes licenses/THIRD-PARTY-NOTICES.txt, the same texts joined into one file.
Run from the repository root; WARAQ_FONTS_DIR names the fonts the build embeds.
"""
import os
import pathlib
import shutil
import subprocess
import sys

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)

tracked = subprocess.check_output(["git", "ls-files", "-z"]).decode("utf-8").split("\0")
sources = []
for name in tracked:
    base = name.rsplit("/", 1)[-1]
    if name and not name.startswith("docs/") and base.startswith(("LICENSE", "NOTICE", "OFL", "COPYING")):
        if not base.endswith((".rs", ".py")):
            sources.append((name.replace("/", "--"), pathlib.Path(name)))
sources.append(("ATTRIBUTION.md", pathlib.Path("ATTRIBUTION.md")))
fonts = pathlib.Path(os.environ["WARAQ_FONTS_DIR"]) / "fonts"
for licence in sorted(fonts.glob("*/OFL.txt")):
    sources.append((f"OFL-{licence.parent.name}.txt", licence))

names = {name for name, _ in sources}
for required in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if required not in names:
        sys.exit(f"licences: {required} is missing")

with open(out / "THIRD-PARTY-NOTICES.txt", "wb") as joined:
    for name, path in sources:
        shutil.copyfile(path, out / name)
        joined.write(f"===== {name} =====\n\n".encode("utf-8"))
        joined.write(path.read_bytes().rstrip() + b"\n\n")
print(f"licences: {len(sources)} files")
