"""Exercise the release packager without a Rust build."""

import hashlib
import json
import runpy
import tempfile
import unittest
import zipfile
from pathlib import Path

# Loading the script directly avoids a tools/__pycache__ directory, which
# Cargo would treat as a crate because the workspace includes tools/*.
release = runpy.run_path(str(Path(__file__).with_name("make-release.py")))


def build_mods(build):
    build.mkdir()
    for name in [*release["PLUGINS"], "xinput1_4"]:
        (build / f"{name}.dll").write_bytes(name.encode())
    (build / "VI-Body-Preset-Installer.exe").write_bytes(b"preset installer")


class ReleaseTest(unittest.TestCase):
    def test_missing_launcher_never_reuses_previous_output(self):
        with tempfile.TemporaryDirectory() as tmp:
            build, out = Path(tmp) / "build", Path(tmp) / "dist"
            build_mods(build)
            out.mkdir()
            (out / "BBC-Continued.exe").write_bytes(b"old launcher")
            with self.assertRaises(FileNotFoundError):
                release["package_release"](build, out)
            self.assertFalse(list(out.glob("*.zip")))

    def test_all_in_one_package(self):
        with tempfile.TemporaryDirectory() as tmp:
            build, out = Path(tmp) / "build", Path(tmp) / "dist"
            build_mods(build)
            (build / "BBC-Continued.exe").write_bytes(b"launcher from this build")

            release["package_release"](build, out)
            catalog_file = out / "catalog.json"
            catalog = json.loads(catalog_file.read_text(encoding="utf-8"))
            version = catalog["version"]
            launcher = out / "BBC-Continued.exe"
            package = out / f"BBC-Continued-Mods-{version}.zip"
            self.assertEqual(launcher.read_bytes(), (build / launcher.name).read_bytes())
            with zipfile.ZipFile(package) as archive:
                copies = [name for name in archive.namelist() if Path(name).name.lower() == launcher.name.lower()]
                self.assertEqual(copies, [launcher.name])
                self.assertEqual(archive.read(launcher.name), launcher.read_bytes())
                self.assertEqual(archive.read("VERSION.txt").decode().strip(), version)
                self.assertEqual(archive.read("mods/bbc_mods.dll"), b"bbc_mods")
                self.assertIn("custom-radios/Edit-Radio-Stations.cmd", archive.namelist())

            sums = (out / "SHA256SUMS.txt").read_text(encoding="utf-8").splitlines()
            for file in [launcher, package, catalog_file]:
                digest = hashlib.sha256(file.read_bytes()).hexdigest()
                self.assertIn(f"{digest}  {file.name}", sums)
                if file != catalog_file:
                    asset = catalog["launcher" if file == launcher else "package"]
                    self.assertEqual(asset["file"], file.name)
                    self.assertEqual(asset["sha256"], digest)
                    self.assertEqual(asset["size"], file.stat().st_size)
                    self.assertEqual(asset["version"], version)


if __name__ == "__main__":
    unittest.main()
