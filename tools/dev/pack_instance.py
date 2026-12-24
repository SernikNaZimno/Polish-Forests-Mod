#!/usr/bin/env python3
"""Puts a finished modpack (.mrpack) into a game folder as a launcher does, without the network (batch RC2 of 1.1).

Usage: python tools/dev/pack_instance.py <pack.mrpack> <game folder> [--without <text>[,<text>...]]

The game folder gets mods/ (every file of the pack that a client may use, the optional ones too, as the Modrinth App
installs them, and the jar of the mod from the pack) and the configuration of the pack. The jars come from the Gradle
cache, where the game tests have the same files (build.gradle); each one is checked with the size and the SHA-512 of the
pack, so a file of the pack that the tests do not know is an error here.
--without leaves out the mods whose file name contains one of the texts (upper and lower case alike).

A folder made by this script is made anew; any other folder that is not empty is refused.
Then: ./gradlew runClientGameTestPack -PpackDir=<game folder> -Pgametest=ui (docs/mapa-testow.md, point 12i)
"""
import argparse
import glob
import hashlib
import json
import os
import shutil
import sys
import zipfile

MARKER = "pack_instance.json"
CACHE = os.path.join(os.environ.get("GRADLE_USER_HOME") or os.path.join(os.path.expanduser("~"), ".gradle"),
                     "caches", "modules-2", "files-2.1")


def cached_jars():
    """The jars of the Gradle cache by SHA-1: the name of the folder above the file, written without leading zeros."""
    jars = {}
    for group in ("maven.modrinth", "net.fabricmc.fabric-api"):
        for path in glob.glob(os.path.join(glob.escape(CACHE), group, "*", "*", "*", "*.jar")):
            jars.setdefault(os.path.basename(os.path.dirname(path)).rjust(40, "0"), path)
    return jars


def inside(folder, name):
    """The path of a file of the pack in the folder; a name that leads out of it is an error."""
    path = os.path.abspath(os.path.join(folder, name))
    if os.path.commonpath([path, os.path.abspath(folder)]) != os.path.abspath(folder):
        raise SystemExit(f"The pack holds a file outside the game folder: {name}")
    return path


def main():
    parser = argparse.ArgumentParser(description="Puts a .mrpack into a game folder, offline.")
    parser.add_argument("pack")
    parser.add_argument("folder")
    parser.add_argument("--without", default="", help="parts of file names of mods to leave out, separated by commas")
    args = parser.parse_args()
    without = [t.lower() for t in args.without.split(",") if t]

    if os.path.isdir(args.folder) and os.listdir(args.folder):
        if not os.path.isfile(os.path.join(args.folder, MARKER)):
            raise SystemExit(f"{args.folder} is not empty and was not made by this script")
        shutil.rmtree(args.folder)
    os.makedirs(args.folder, exist_ok=True)
    # First, so that the folder of an interrupted run can be made anew.
    marker = os.path.join(args.folder, MARKER)
    with open(marker, "w", encoding="utf-8") as f:
        json.dump({"pack": os.path.abspath(args.pack), "complete": False}, f)

    jars = cached_jars()
    installed, left_out, missing = [], [], []
    with zipfile.ZipFile(args.pack) as z:
        index = json.loads(z.read("modrinth.index.json"))
        for entry in index["files"]:
            name = entry["path"]
            if entry.get("env", {}).get("client") == "unsupported" or any(t in name.lower() for t in without):
                left_out.append(name)
                continue
            source = jars.get(entry["hashes"]["sha1"])
            if source is None:
                missing.append(name)
                continue
            with open(source, "rb") as f:
                data = f.read()
            if len(data) != entry["fileSize"] or hashlib.sha512(data).hexdigest() != entry["hashes"]["sha512"]:
                raise SystemExit(f"{source} is not the file of the pack ({name}): another size or SHA-512")
            target = inside(args.folder, name)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            with open(target, "wb") as f:
                f.write(data)
            installed.append(name)
        if missing:
            raise SystemExit("Not in the Gradle cache, so no game test ever ran with these files: " + ", ".join(missing))
        # The files of the client go over the common ones, as the format says.
        for prefix in ("overrides/", "client-overrides/"):
            for name in sorted(n for n in z.namelist() if n.startswith(prefix) and not n.endswith("/")):
                target = inside(args.folder, name[len(prefix):])
                os.makedirs(os.path.dirname(target), exist_ok=True)
                with open(target, "wb") as f:
                    f.write(z.read(name))
                installed.append(name[len(prefix):])

    with open(args.pack, "rb") as f:
        sha1 = hashlib.sha1(f.read()).hexdigest()
    with open(marker, "w", encoding="utf-8") as f:
        json.dump({"pack": os.path.abspath(args.pack), "sha1": sha1, "version": index["versionId"], "dependencies": index["dependencies"],
                   "files": installed, "left_out": left_out, "complete": True}, f, indent=1)
    print(f"{index['name']} {index['versionId']} (sha1 {sha1}) in {args.folder}: {len(installed)} files, "
          f"{sum(n.startswith('mods/') for n in installed)} of them mods; left out: {', '.join(left_out) or 'none'}")


if __name__ == "__main__":
    sys.exit(main())
