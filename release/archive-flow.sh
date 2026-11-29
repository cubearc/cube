#!/usr/bin/env bash
set -euo pipefail

assets=$1
version=$2
target=$3
previous_assets=$4
previous=$5
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/extracted" "$scratch/bin" "$scratch/notices"

install_archive() {
    local directory=$1 release_version=$2 destination=$scratch/extracted
    tar -xzf "$directory/cube-$release_version-$target.tar.gz" -C "$destination"
    install -m 0755 "$destination/cube" "$scratch/bin/cube"
    install -m 0644 "$destination/LICENSE" "$destination/THIRD_PARTY_NOTICES" "$scratch/notices"
    bash release/smoke.sh "$scratch/bin/cube" "$release_version"
}

if [[ -n "$previous" ]]; then
    install_archive "$previous_assets" "$previous"
fi
install_archive "$assets" "$version"
rm "$scratch/bin/cube" "$scratch/notices/LICENSE" "$scratch/notices/THIRD_PARTY_NOTICES"
test ! -e "$scratch/bin/cube"
printf 'Verified archive install and removal for %s.\n' "$target"
if [[ -n "$previous" ]]; then printf 'Verified archive upgrade %s to %s.\n' "$previous" "$version"; fi
