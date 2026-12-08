"""Render the Arabic interface and Arabic type offscreen with the `snapshot` example.

Run from the repository root after `cargo build -p photowaraq-ui-egui --example snapshot`.
"""
import json
import pathlib
import subprocess
import sys

OUT = pathlib.Path("arabic-shots")
OUT.mkdir(exist_ok=True)


def run(command, **params):
    return ["engine.execute", {"command": command, "params": params}]


def menu(command):
    return ["ui.menu.invoke", {"id": command}]


ARABIC = run("prefs.set", path="interface.language", value="ar")
NEW = run("file.new", width=1200, height=700)


def text(y, value):
    return run("type.create", x=80, y=y, size=60, text=value)


SHOTS = {
    "01-home": ([ARABIC], []),
    "02-editor-type": (
        [
            ARABIC,
            NEW,
            text(130, "السلام عليكم ورحمة الله"),
            text(270, "اللُّغَةُ العَرَبِيَّةُ: لا لأ لإ لآ"),
            text(410, "إصدار 2026 من PhotoWaraq بنسبة 100%"),
            text(550, "(أقواس) و«علامات» ١٢٣"),
        ],
        [],
    ),
    "03-about": ([ARABIC, menu("help.about")], []),
    "04-preferences": ([ARABIC, menu("edit.preferences.general")], []),
    "05-image-size": ([ARABIC, NEW, menu("image.imageSize")], []),
    "06-top-menu": ([ARABIC, NEW], ["--click-at", "1350,16"]),
    "07-integrations": ([ARABIC, menu("edit.preferences.integrations")], []),
}

failed = []
for name, (script, extra) in SHOTS.items():
    out = OUT / f"{name}.png"
    cmd = [
        "cargo", "run", "--locked", "-q", "-p", "photowaraq-ui-egui", "--example", "snapshot", "--",
        "--out", str(out), "--size", "1440x900", "--scale", "1.25", "--safe-gpu",
        "--script", json.dumps(script, ensure_ascii=True),
    ] + extra
    result = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    print(f"== {name}: exit {result.returncode}\n{result.stderr[-3000:]}")
    if result.returncode != 0 or not out.is_file() or '"ok":false' in result.stderr.replace(" ", ""):
        failed.append(name)

if failed:
    sys.exit(f"arabic render failed: {failed}")
