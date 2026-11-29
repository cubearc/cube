"""Build and verify Cube CLI distribution assets for one Cargo version."""

import argparse
import hashlib
import re
import shutil
import subprocess
import tarfile
import tempfile
import zipfile
from collections.abc import Callable
from pathlib import Path

import tomllib

ROOT = Path(__file__).resolve().parents[1]
TARGETS = (
    "x86_64-unknown-linux-gnu",
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
    "x86_64-pc-windows-msvc",
)
NOTICES = ("LICENSE", "THIRD_PARTY_NOTICES")
MANIFEST = "SHA256SUMS"
VERSION = re.compile(r"(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)", re.ASCII)


def cli_version():
    with (ROOT / "crates/cube-cli/Cargo.toml").open("rb") as manifest:
        version = tomllib.load(manifest)["package"]["version"]
    if version == {"workspace": True}:
        with (ROOT / "Cargo.toml").open("rb") as manifest:
            version = tomllib.load(manifest)["workspace"]["package"]["version"]
    if not isinstance(version, str) or not VERSION.fullmatch(version):
        raise ValueError("CLI version must be a stable three-part version")
    return version


def checked_version(tag):
    version = cli_version()
    if tag != f"v{version}":
        raise ValueError(f"Release tag must be v{version} for this Cube CLI checkout")
    return version


def archive_name(target, version):
    suffix = "zip" if target.endswith("msvc") else "tar.gz"
    return f"cube-{version}-{target}.{suffix}"


def deb_name(version):
    return f"cube_{version}_amd64.deb"


def msi_name(version):
    return f"cube-{version}-x86_64-pc-windows-msvc.msi"


def asset_names(version):
    return tuple(archive_name(target, version) for target in TARGETS) + (
        msi_name(version),
        deb_name(version),
    )


def copy_payload(binary, stage, *, windows=False):
    stage.mkdir(parents=True, exist_ok=True)
    executable = stage / ("cube.exe" if windows else "cube")
    shutil.copyfile(binary, executable)
    executable.chmod(0o755)
    for notice in NOTICES:
        shutil.copyfile(ROOT / notice, stage / notice)
        (stage / notice).chmod(0o644)


def make_archive(target, version, binary, output):
    windows = target.endswith("msvc")
    output.mkdir(parents=True, exist_ok=True)
    archive = output / archive_name(target, version)
    with tempfile.TemporaryDirectory() as staging:
        stage = Path(staging)
        copy_payload(binary, stage, windows=windows)
        files = sorted(stage.iterdir())
        if windows:
            with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as handle:
                for file in files:
                    handle.write(file, file.name)
        else:
            with tarfile.open(archive, "w:gz") as handle:
                for file in files:
                    info = handle.gettarinfo(file, file.name)
                    info.mode = 0o755 if file.name == "cube" else 0o644
                    info.uid = info.gid = 0
                    info.uname = info.gname = "root"
                    with file.open("rb") as data:
                        handle.addfile(info, data)
    return archive


def make_deb(version, binary, output):
    output.mkdir(parents=True, exist_ok=True)
    result = output / deb_name(version)
    with tempfile.TemporaryDirectory() as directory:
        stage = Path(directory)
        control = stage / "DEBIAN"
        control.mkdir()
        (control / "control").write_text(
            "Package: cube\n"
            f"Version: {version}\n"
            "Architecture: amd64\n"
            "Maintainer: CubeArc <cubearc@users.noreply.github.com>\n"
            "Section: utils\n"
            "Priority: optional\n"
            "Depends: libc6 (>= 2.35), libgcc-s1\n"
            "Homepage: https://github.com/cubearc/cube\n"
            "Description: CubeArc command-line tools\n"
            " Transform bytes and text and run reusable local pipelines.\n",
            encoding="utf-8",
        )
        staging = stage / "usr/bin"
        copy_payload(binary, staging)
        documentation = stage / "usr/share/doc/cube"
        documentation.mkdir(parents=True)
        for notice in NOTICES:
            (staging / notice).replace(documentation / notice)
        shutil.copyfile(ROOT / "LICENSE", documentation / "copyright")
        subprocess.run(
            ["dpkg-deb", "--root-owner-group", "-Zxz", "--build", stage, result],
            check=True,
        )
    return result


def digest(path):
    with path.open("rb") as asset:
        return hashlib.file_digest(asset, "sha256").hexdigest()


def write_checksums(directory, version):
    sums = {name: digest(directory / name) for name in sorted(asset_names(version))}
    (directory / MANIFEST).write_text(
        "".join(f"{value}  {name}\n" for name, value in sums.items()), encoding="ascii"
    )


def verify_checksums(directory, version):
    expected = set(asset_names(version))
    data = (directory / MANIFEST).read_text(encoding="ascii").splitlines()
    rows = {}
    for line in data:
        value, separator, name = line.partition("  ")
        if (
            not separator
            or not re.fullmatch(r"[0-9a-f]{64}", value)
            or name not in expected
            or name in rows
        ):
            raise ValueError(f"Unexpected checksum entry {line!r}")
        rows[name] = value
    if rows.keys() != expected:
        raise ValueError("Checksum manifest does not cover the complete release matrix")
    for name, value in rows.items():
        if digest(directory / name) != value:
            raise ValueError(f"Checksum mismatch for {name}")
    return rows


def print_formula(directory, version):
    sums = verify_checksums(directory, version)

    def entries(target, indent):
        name = archive_name(target, version)
        url = f"https://github.com/cubearc/cube/releases/download/v{version}/{name}"
        return f'{indent}url "{url}"\n{indent}sha256 "{sums[name]}"'

    print(f'''class Cube < Formula
  desc "Transform bytes and text and run reusable local pipelines"
  homepage "https://github.com/cubearc/cube"
  version "{version}"
  license "Apache-2.0"

  on_macos do
    depends_on macos: :tahoe
    on_arm do
{entries("aarch64-apple-darwin", "      ")}
    end
    on_intel do
{entries("x86_64-apple-darwin", "      ")}
    end
  end
  on_linux do
    depends_on arch: :x86_64
{entries("x86_64-unknown-linux-gnu", "    ")}
  end

  def install
    bin.install "cube"
    pkgshare.install "LICENSE", "THIRD_PARTY_NOTICES"
  end

  test do
    assert_equal "cube #{{version}}", shell_output("#{{bin}}/cube --version").strip
    assert_equal "48656c6c6f",
                 shell_output("#{{bin}}/cube decode base64 SGVsbG8=").strip
  end
end''')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    plan = commands.add_parser("version")
    plan.add_argument("--tag")
    archive = commands.add_parser("archive")
    archive.add_argument("target", choices=TARGETS)
    for subcommand in (
        archive,
        commands.add_parser("deb"),
        commands.add_parser("windows-payload"),
    ):
        subcommand.add_argument("binary", type=Path)
        subcommand.add_argument("output", type=Path)
    handlers: dict[str, Callable] = {
        "manifest": write_checksums,
        "verify": verify_checksums,
        "formula": print_formula,
    }
    for name in handlers:
        command = commands.add_parser(name)
        command.add_argument("output", type=Path)
        command.add_argument("tag")
    args = parser.parse_args()
    match args.command:
        case "version":
            print(checked_version(args.tag) if args.tag else cli_version())
        case "archive":
            print(make_archive(args.target, cli_version(), args.binary, args.output))
        case "deb":
            print(make_deb(cli_version(), args.binary, args.output))
        case "windows-payload":
            copy_payload(args.binary, args.output, windows=True)
        case name:
            if not re.fullmatch(r"v" + VERSION.pattern, args.tag, re.ASCII):
                parser.error("tag must be vMAJOR.MINOR.PATCH")
            handlers[name](args.output, args.tag[1:])


if __name__ == "__main__":
    main()
