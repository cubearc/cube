#!/usr/bin/env bash
set -euo pipefail

# Jammy supplies glibc 2.35 for the shared Linux archive and Debian package.
export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install --yes --no-install-recommends build-essential ca-certificates curl python3.11 file
rustup_dir=$(mktemp -d)
trap 'rm -rf "$rustup_dir"' EXIT
export RUSTUP_HOME="$rustup_dir/rustup"
export CARGO_HOME=$PWD/release-cargo
export PATH="$CARGO_HOME/bin:$PATH"
rust_version=$(sed -nE 's/^channel = "([^"]+)"$/\1/p' rust-toolchain.toml)
test -n "$rust_version"
if ! command -v rustup >/dev/null; then
    curl -fsS --proto '=https' https://sh.rustup.rs -o "$rustup_dir/rustup-init.sh"
    sh "$rustup_dir/rustup-init.sh" -y --no-modify-path --default-toolchain none --profile minimal
fi
rustup toolchain install "$rust_version" --profile minimal
cargo "+$rust_version" build --package cube-cli --bin cube --release --locked --target x86_64-unknown-linux-gnu
binary=target/x86_64-unknown-linux-gnu/release/cube
file "$binary"
ldd "$binary"
readelf --version-info "$binary" | grep -oE 'GLIBC_[0-9.]+' | sort -Vu
python3.11 release/package.py archive x86_64-unknown-linux-gnu "$binary" dist
python3.11 release/package.py deb "$binary" dist
dpkg-deb --info dist/*.deb
dpkg-deb --contents dist/*.deb
bash release/smoke.sh "$binary" "$(python3.11 release/package.py version)"
