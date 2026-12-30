"""Builds a release: python tools/make-release.py dist"""

import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
TARGET = pathlib.Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
PLUGINS = ["bbc_mods", "car_wardrobe", "chainsaw", "custom_radio", "lucia_emotes", "salon_plus", "vi_body"]
FOLDERS = {
    "mods/intimacy/climax": "mods/intimacy/climax",
    "mods/intimacy/packs": "mods/intimacy/packs",
    "mods/lucia-emotes/poses": "mods/lucia_emotes/poses",
    "mods/vi-body/starter-presets": "mods/body_studio/presets",
}
FILES = {
    "mods/custom-radio/tools/Edit-Radio-Stations.cmd": "custom-radios/Edit-Radio-Stations.cmd",
    "mods/custom-radio/tools/HOW-TO-ADD-MUSIC.txt": "custom-radios/HOW-TO-ADD-MUSIC.txt",
    "mods/custom-radio/tools/radio-editor.ps1": "custom-radios/tools/radio-editor.ps1",
    "tools/package-readme.txt": "README.txt",
    "CHANGELOG.md": "CHANGELOG.txt",
    "LICENSE": "LICENSE.txt",
}


def compile_all():
    home = pathlib.Path.home()
    cargo, rustup = os.environ.get("CARGO_HOME") or home / ".cargo", os.environ.get("RUSTUP_HOME") or home / ".rustup"
    names = {cargo: "cargo", rustup: "rustup", TARGET: "target", ROOT: "bbc-continued"}
    flags = [f"--remap-path-prefix={folder}={name}" for folder, name in names.items()]
    environment = os.environ | {"CARGO_ENCODED_RUSTFLAGS": "\x1f".join(flags)}
    subprocess.run(["cargo", "build", "--release", "--workspace", "--locked"], cwd=ROOT, env=environment, check=True)
    return TARGET / "release"


def contents(build, launcher):
    yield launcher, launcher.name
    for name in PLUGINS:
        yield build / f"{name}.dll", f"mods/{name}.dll"
    yield build / "xinput1_4.dll", "older-ports/xinput1_4.dll"
    yield build / "VI-Body-Preset-Installer.exe", "VI-Body-Preset-Installer.exe"
    for source, target in FILES.items():
        yield ROOT / source, target
    for source, target in FOLDERS.items():
        folder = ROOT / source
        for file in folder.rglob("*"):
            if file.is_file():
                yield file, f"{target}/{file.relative_to(folder).as_posix()}"


def asset(file, version):
    data = file.read_bytes()
    return {"version": version, "file": file.name, "sha256": hashlib.sha256(data).hexdigest(), "size": len(data)}


def package_release(build, out):
    version = re.search(r'^version = "(.+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"), re.M)[1]
    out.mkdir(parents=True, exist_ok=True)
    launcher = pathlib.Path(shutil.copy2(build / "BBC-Continued.exe", out))
    package = out / f"BBC-Continued-Mods-{version}.zip"
    with zipfile.ZipFile(package, "w") as zipped:
        zipped.writestr(zipfile.ZipInfo("VERSION.txt"), version + "\n")
        for file, name in sorted(contents(build, launcher), key=lambda entry: entry[1]):
            zipped.writestr(zipfile.ZipInfo(name), file.read_bytes(), zipfile.ZIP_DEFLATED, 9)
    catalog = json.loads((ROOT / "launcher" / "catalog.json").read_text(encoding="utf-8"))
    catalog |= {"version": version, "launcher": asset(launcher, version), "package": asset(package, version)}
    (out / "catalog.json").write_text(json.dumps(catalog, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    files = [launcher, package, out / "catalog.json"]
    sums = [f"{hashlib.sha256(file.read_bytes()).hexdigest()}  {file.name}\n" for file in files]
    (out / "SHA256SUMS.txt").write_text("".join(sums), encoding="utf-8", newline="\n")
    print("".join(sums), end="")


if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1])
    package_release(compile_all(), out)
