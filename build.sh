#!/bin/sh
set -eu
cd "$(dirname "$0")"
CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target} plugin-pack mute-all --out .
