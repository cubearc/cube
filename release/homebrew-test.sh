#!/usr/bin/env bash
set -euo pipefail

version=$1
previous=$2
export HOMEBREW_NO_AUTO_UPDATE=1
formula=cubearc/tap/cube
brew tap cubearc/tap
tap=$(brew --repository cubearc/tap)
git -C "$tap" fetch origin main --unshallow 2>/dev/null || git -C "$tap" fetch origin main
latest=$(git -C "$tap" rev-parse origin/main)
if [[ -n "$previous" ]]; then
    older=$(git -C "$tap" log origin/main --fixed-strings --grep="Cube CLI v$previous" -1 --format=%H -- Formula/cube.rb)
    test -n "$older"
    git -C "$tap" checkout --detach "$older"
    brew install "$formula"
    bash release/smoke.sh "$(brew --prefix "$formula")/bin/cube" "$previous"
    git -C "$tap" checkout --detach "$latest"
    brew upgrade "$formula"
    bash release/smoke.sh "$(brew --prefix "$formula")/bin/cube" "$version"
    brew uninstall "$formula"
    printf 'Verified Homebrew upgrade %s to %s.\n' "$previous" "$version"
fi
brew install "$formula"
bash release/smoke.sh "$(brew --prefix "$formula")/bin/cube" "$version"
test -s "$(brew --prefix "$formula")/share/cube/LICENSE"
test -s "$(brew --prefix "$formula")/share/cube/THIRD_PARTY_NOTICES"
brew test "$formula"
brew uninstall "$formula"
if command -v cube; then exit 1; fi
printf 'Verified Homebrew fresh install and removal on %s.\n' "$(uname -sm)"
