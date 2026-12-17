"""Build both native distributions from a Linux host with MinGW-w64."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import tarfile
import zipfile

root = Path(__file__).resolve().parents[1]
os.chdir(root)
out = Path(os.environ.get("DUCK_OUTPUT", "release"))
if out.exists() and any(out.iterdir()):
    raise SystemExit(f"Use DUCK_OUTPUT to select an empty directory. Existing files in {out} were preserved.")
out.mkdir(exist_ok=True, parents=True)
win = "x86_64-pc-windows-gnu"
linux = "x86_64-unknown-linux-gnu"
subprocess.run(["cargo", "build", "--release", "--locked", "--target", linux, "--target", win], check=True)

def notices(target):
    packages = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target
    ]))["packages"]
    lines = ["csTimer module 0.1.5 · Shuang Chen · GPL-3.0\nhttps://github.com/cs0x7f/cstimer"]
    lines.extend(p.read_text() for p in sorted(Path("assets").rglob("*LICENSE*")))
    lines.extend(Path("assets", n).read_text() for n in ["GOOGLE-NOTICES.txt", "Apache-2.0.txt"])
    texts = {}
    for package in packages:
        if not package["source"]:
            continue
        path = Path(package["manifest_path"]).parent
        name = package["name"]
        title = f"{name} {package['version']}  {package['license'] or ''}"
        lines.append(title + "  " + (package["repository"] or ""))
        files = [p for p in path.iterdir() if p.is_file() and p.name.lower().startswith(("licen", "copying", "notice", "copyright"))]
        if name == "rquickjs-sys":
            files.append(path / "quickjs/LICENSE")
        if name == "epaint_default_fonts":
            files.extend((path / "fonts").glob("*.txt"))
        for file in sorted(files):
            text = file.read_text(errors="replace").strip()
            texts.setdefault(text, []).append(name)
    lines.extend(", ".join(names)+"\n"+text for text,names in texts.items())
    return "\n\n".join(lines)

def zip_dir(folder, archive, prefix):
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=8) as z:
        for path in sorted(folder.rglob("*")):
            if path.is_file():
                z.write(path, prefix / path.relative_to(folder))

source = out / "source.zip"
with zipfile.ZipFile(source,"w",zipfile.ZIP_DEFLATED) as z:
    for name in ["README.md","Cargo.toml","Cargo.lock","build.rs","LICENSE","src","assets","vendor","scripts","docs","CONTRIBUTING.md",".gitignore"]:
        path = Path(name)
        for file in sorted(path.rglob("*")) if path.is_dir() else [path]:
            if file.is_file() and "__pycache__" not in file.parts:
                z.write(file)

archives = [source]
for target, dirname, exe, binary in [
    (linux, "Duck Timer-linux-x64", "Duck Timer", Path("target",linux,"release/duck-timer")),
    (win, "Duck Timer-win32-x64", "Duck Timer.exe", Path("target",win,"release/duck-timer.exe")),
]:
    folder = out / dirname
    folder.mkdir()
    shutil.copy2(binary,folder/exe)
    shutil.copytree("docs", folder / "docs")
    shutil.copy2("CONTRIBUTING.md", folder)
    for extra in [source, Path("README.md"), Path("LICENSE")]:
        shutil.copy2(extra,folder/extra.name)
    (folder/"NOTICES.txt").write_text(notices(target))
    if target==win:
        archive=out/"Duck-Timer-Windows-x64.zip"
        zip_dir(folder, archive, Path("Duck Timer"))
    else:
        archive=out/"Duck-Timer-Linux-x64.tar.gz"
        with tarfile.open(archive, "w:gz") as tar:
            tar.add(folder,arcname=dirname)
    archives.append(archive)
with (out/"SHA256SUMS").open("w") as sums:
    for file in archives:
        print(hashlib.sha256(file.read_bytes()).hexdigest(),file.name,sep="  ",file=sums)
