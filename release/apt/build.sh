#!/usr/bin/env bash
set -euo pipefail

site=$(realpath -m "$1")
shift
(( $# > 0 ))
key_directory=$(cd "$(dirname "$0")" && pwd)
fingerprint=$(cat "$key_directory/fingerprint")
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export GNUPGHOME=$scratch
gpg --batch --import "$key_directory/cubearc-archive-keyring.asc"
exported=$(gpg --batch --with-colons --fingerprint "$fingerprint" | awk -F: '$1=="fpr" {print $10; exit}')
test "$exported" = "$fingerprint"
printf '%s' "${CUBE_APT_SIGNING_KEY:?Missing APT signing secret}" | gpg --batch --import
unset CUBE_APT_SIGNING_KEY

mkdir -p "$site/apt/pool/main/c/cube" "$site/apt/dists/stable/main/binary-amd64"
for package in "$@"; do
    test "$(dpkg-deb --field "$package" Package)" = cube
    test "$(dpkg-deb --field "$package" Architecture)" = amd64
    version=$(dpkg-deb --field "$package" Version)
    test "$(basename "$package")" = "cube_${version}_amd64.deb"
    cp "$package" "$site/apt/pool/main/c/cube/"
done
cd "$site/apt"
gpg --batch --export "$fingerprint" > cubearc-archive-keyring.gpg
index=dists/stable/main/binary-amd64/Packages
apt-ftparchive packages pool > "$index"
gzip -n -k "$index"
apt-ftparchive     -o APT::FTPArchive::Release::Origin=CubeArc     -o APT::FTPArchive::Release::Label='CubeArc CLI'     -o APT::FTPArchive::Release::Suite=stable     -o APT::FTPArchive::Release::Codename=stable     -o APT::FTPArchive::Release::Architectures=amd64     -o APT::FTPArchive::Release::Components=main     release dists/stable > "$scratch/Release"
mv "$scratch/Release" dists/stable/Release
gpg --batch --yes --local-user "$fingerprint" --clearsign --output dists/stable/InRelease dists/stable/Release
gpg --batch --yes --local-user "$fingerprint" --detach-sign --output dists/stable/Release.gpg dists/stable/Release
gpgv --keyring "$PWD/cubearc-archive-keyring.gpg" dists/stable/InRelease
cat > "$site/index.html" <<'HTML'
<!doctype html>
<html lang="en">
<meta charset="utf-8">
<title>Cube CLI packages</title>
<h1>Cube CLI packages</h1>
<ul>
<li><a href="https://cubearc.github.io/docs/cube/installation.html">Installation instructions</a></li>
<li><a href="https://github.com/cubearc/cube/releases">Release assets and checksums</a></li>
<li><a href="apt/cubearc-archive-keyring.gpg">APT public key</a></li>
<li><a href="apt/dists/stable/InRelease">Signed APT index</a></li>
</ul>
</html>
HTML
