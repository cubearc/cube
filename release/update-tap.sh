#!/usr/bin/env bash
set -euo pipefail

tag=$1
assets=$2
python release/release.py verify-latest "$tag"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
install -m 0700 -d "$scratch/ssh"
printf '%s\n' "${CUBE_TAP_DEPLOY_KEY:?Missing Homebrew deploy key}" > "$scratch/ssh/key"
unset CUBE_TAP_DEPLOY_KEY
chmod 0600 "$scratch/ssh/key"
gh api /meta --jq '.ssh_keys[] | select(startswith("ssh-ed25519 ")) | "github.com " + .' > "$scratch/ssh/known_hosts"
test -s "$scratch/ssh/known_hosts"
git clone --branch main https://github.com/cubearc/homebrew-tap.git "$scratch/tap"
mkdir -p "$scratch/tap/Formula"
python release/package.py formula "$assets" "$tag" > "$scratch/tap/Formula/cube.rb"
ruby -c "$scratch/tap/Formula/cube.rb"
git -C "$scratch/tap" add Formula/cube.rb
if git -C "$scratch/tap" diff --cached --quiet; then
    exit
fi
git -C "$scratch/tap"     -c user.name='CubeArc Release' -c user.email='cubearc@users.noreply.github.com'     commit -m "Cube CLI $tag"
export GIT_SSH_COMMAND="ssh -o BatchMode=yes -o IdentitiesOnly=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile=$scratch/ssh/known_hosts -i $scratch/ssh/key"
git -C "$scratch/tap" push git@github.com:cubearc/homebrew-tap.git HEAD:refs/heads/main
