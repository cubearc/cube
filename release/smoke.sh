#!/usr/bin/env bash
set -euo pipefail

cube=$1
version=$2
test "$("$cube" --version)" = "cube $version"
test "$("$cube" decode base64 SGVsbG8= --output raw)" = Hello
test "$("$cube" decode base64 SGVsbG8=)" = 48656c6c6f
printf 'Cube %s passed version and byte-exact CLI checks on %s.\n' "$version" "$(uname -sm)"
