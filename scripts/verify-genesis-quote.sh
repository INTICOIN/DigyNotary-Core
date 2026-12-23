#!/usr/bin/env bash
set -euo pipefail

hex='4c6120766572646164207669766520656e2063616461206e6f646f2c207369206c6f20617061676173206572657320756e20636f72727570746f'
expected='La verdad vive en cada nodo, si lo apagas eres un corrupto'

if ! command -v xxd >/dev/null 2>&1; then
    echo "ERROR: xxd is required" >&2
    exit 1
fi

decoded="$(printf '%s' "$hex" | xxd -r -p)"
if [[ "$decoded" != "$expected" ]]; then
    echo "ERROR: genesis quote mismatch" >&2
    exit 1
fi

echo "Genesis quote verified: $decoded"
