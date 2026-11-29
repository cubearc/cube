"""Select and verify public Cube releases and publish release assets safely."""

import argparse
import json
import os
import subprocess
import tempfile
from pathlib import Path

from package import MANIFEST, VERSION, asset_names, verify_checksums, write_checksums

REPO = "cubearc/cube"


def gh(*args, check=True):
    return subprocess.run(["gh", *args], check=check, text=True, stdout=subprocess.PIPE)


def version_key(tag):
    return tuple(map(int, tag[1:].split(".")))


def published_tags():
    pages = json.loads(
        gh(
            "api", "--paginate", "--slurp", f"/repos/{REPO}/releases?per_page=100"
        ).stdout
    )
    return sorted(
        {
            row["tag_name"]
            for page in pages
            for row in page
            if not row["draft"]
            and not row["prerelease"]
            and row["tag_name"].startswith("v")
            and VERSION.fullmatch(row["tag_name"][1:])
        },
        key=version_key,
    )


def download(tag, directory):
    directory.mkdir(parents=True, exist_ok=True)
    gh(
        "release",
        "download",
        tag,
        "--repo",
        REPO,
        "--dir",
        str(directory),
        "--pattern",
        "cube-*.tar.gz",
        "--pattern",
        "cube-*.zip",
        "--pattern",
        "cube-*.msi",
        "--pattern",
        "cube_*_amd64.deb",
        "--pattern",
        MANIFEST,
    )
    return verify_checksums(directory, tag[1:])


def publish(tag, directory):
    write_checksums(directory, tag[1:])
    original = verify_checksums(directory, tag[1:])
    result = gh(
        "release",
        "view",
        tag,
        "--repo",
        REPO,
        "--json",
        "isDraft,isPrerelease,tagName",
        check=False,
    )
    if result.returncode:
        run = os.environ["GITHUB_RUN_ID"]
        gh(
            "release",
            "create",
            tag,
            "--repo",
            REPO,
            "--verify-tag",
            "--draft",
            "--title",
            f"Cube CLI {tag[1:]}",
            "--notes",
            "CLI archives, Windows MSI and Debian package. "
            "Verify SHA256SUMS before installing. "
            f"The Windows executable and MSI are unsigned. See the [release workflow]"
            f"(https://github.com/{REPO}/actions/runs/{run}) for validation.",
        )
    else:
        release = json.loads(result.stdout)
        if release["tagName"] != tag or release["isPrerelease"]:
            raise ValueError("Release identity does not match the stable tag")
        if not release["isDraft"]:
            with tempfile.TemporaryDirectory() as scratch:
                download(tag, Path(scratch))
            return
    gh(
        "release",
        "upload",
        tag,
        "--repo",
        REPO,
        "--clobber",
        *(str(directory / name) for name in (*asset_names(tag[1:]), MANIFEST)),
    )
    with tempfile.TemporaryDirectory() as scratch:
        if download(tag, Path(scratch)) != original:
            raise ValueError("Draft release does not contain the staged assets")
    gh("release", "edit", tag, "--repo", REPO, "--draft=false", "--latest")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "command", choices=("previous", "verify-latest", "download", "publish")
    )
    parser.add_argument("tag")
    parser.add_argument("directory", nargs="?", type=Path)
    args = parser.parse_args()
    if not args.tag.startswith("v") or not VERSION.fullmatch(args.tag[1:]):
        parser.error("tag must be vMAJOR.MINOR.PATCH")
    match args.command:
        case "previous":
            tags = published_tags()
            if tags and version_key(tags[-1]) > version_key(args.tag):
                raise ValueError(f"Refusing to replace newer public release {tags[-1]}")
            print(
                next(
                    (
                        tag
                        for tag in reversed(tags)
                        if version_key(tag) < version_key(args.tag)
                    ),
                    "",
                )
            )
        case "verify-latest":
            if published_tags()[-1:] != [args.tag]:
                raise ValueError(
                    "Distribution channels require the latest stable release"
                )
        case "download" | "publish":
            if not args.directory:
                parser.error("a directory is required")
            (download if args.command == "download" else publish)(
                args.tag, args.directory
            )


if __name__ == "__main__":
    main()
