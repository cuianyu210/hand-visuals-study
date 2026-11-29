"""Package the source-only starter, including chapter checkpoints and tests."""
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "practice"
OUTPUT = ROOT / "assets/downloads/hand-notes-godot-rust.zip"
EXCLUDED = {"target", ".godot", ".git", "__pycache__"}

required = ["rust/Cargo.lock", "rust/src/lesson.rs", "godot/project.godot",
            "godot/main.tscn", "godot/hand_notes.gdextension"]
for name in required:
    if not (SOURCE / name).is_file():
        raise SystemExit(f"Missing required starter file: {name}")
lesson = (SOURCE / "rust/src/lesson.rs").read_text(encoding="utf-8-sig")
if "pub const STAGE: u8 = 0;" not in lesson:
    raise SystemExit("The downloadable starter must begin at stage 0.")

files = sorted(p for p in SOURCE.rglob("*") if p.is_file()
               and not any(part in EXCLUDED for part in p.relative_to(SOURCE).parts)
               and p.suffix not in {".log", ".uid"})
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
with ZipFile(OUTPUT, "w", compression=ZIP_DEFLATED) as archive:
    for source in files:
        name = source.relative_to(SOURCE).as_posix()
        info = ZipInfo(name, date_time=(2026, 11, 29, 0, 0, 0))
        info.compress_type = ZIP_DEFLATED
        info.external_attr = 0o100644 << 16
        archive.writestr(info, source.read_bytes())
with ZipFile(OUTPUT) as archive:
    if archive.testzip() is not None:
        raise SystemExit("Archive integrity check failed.")
print(f"Packaged {len(files)} source files ({OUTPUT.stat().st_size:,} bytes): {OUTPUT}")
