#!/usr/bin/env bash
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive

base=$1
version=$2
previous=$3
fingerprint=$(cat release/apt/fingerprint)
. /etc/os-release
dist="$ID $VERSION_ID"
test "$(dpkg --print-architecture)" = amd64
apt-get update -qq
apt-get install -y --no-install-recommends ca-certificates curl gpg
install -d -m 0755 /etc/apt/keyrings
curl -fsS --proto '=https' "$base/cubearc-archive-keyring.gpg" -o /etc/apt/keyrings/cubearc.gpg
chmod 0644 /etc/apt/keyrings/cubearc.gpg
actual=$(gpg --batch --show-keys --with-colons /etc/apt/keyrings/cubearc.gpg | awk -F: '$1=="fpr" {print $10; exit}')
test "$actual" = "$fingerprint"
printf 'deb [arch=amd64 signed-by=/etc/apt/keyrings/cubearc.gpg] %s stable main\n' "$base" > /etc/apt/sources.list.d/cubearc.list
apt-get update
apt-cache policy cube
if [[ -n "$previous" ]]; then
    apt-get install -y --no-install-recommends "cube=$previous"
    bash release/smoke.sh /usr/bin/cube "$previous"
    apt-get install -y --only-upgrade cube
    bash release/smoke.sh /usr/bin/cube "$version"
    apt-get remove -y cube
fi
apt-get install -y --no-install-recommends cube
test "$(dpkg-query -W -f='${Version}' cube)" = "$version"
bash release/smoke.sh /usr/bin/cube "$version"
apt-get remove -y cube
if command -v cube; then exit 1; fi
test ! -e /usr/share/doc/cube/THIRD_PARTY_NOTICES
printf 'Verified the signed APT repository, fresh install and removal on %s.\n' "$dist"
if [[ -n "$previous" ]]; then printf 'Verified APT upgrade %s to %s.\n' "$previous" "$version"; fi

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cd "$scratch"
install_release_deb() {
    local candidate=$1 name url payload
    name="cube_${candidate}_amd64.deb"
    url="https://github.com/cubearc/cube/releases/download/v$candidate"
    curl -fsSLO "$url/$name"
    curl -fsSLO "$url/SHA256SUMS"
    grep -F "  $name" SHA256SUMS | sha256sum -c -
    # Minimal images may exclude documentation during installation.
    payload="payload-$candidate"
    dpkg-deb --extract "$name" "$payload"
    test -s "$payload/usr/share/doc/cube/LICENSE"
    test -s "$payload/usr/share/doc/cube/THIRD_PARTY_NOTICES"
    apt-get install -y --no-install-recommends "./$name"
    bash /src/release/smoke.sh /usr/bin/cube "$candidate"
}
if [[ -n "$previous" ]]; then
    install_release_deb "$previous"
fi
install_release_deb "$version"
apt-get remove -y cube
if command -v cube; then exit 1; fi
printf 'Verified direct .deb installation and removal on %s.\n' "$dist"
if [[ -n "$previous" ]]; then printf 'Verified direct .deb upgrade %s to %s.\n' "$previous" "$version"; fi
