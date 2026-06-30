#!/bin/bash

# Set "chatgpt.cliExecutable": "/Users/<USERNAME>/code/raphael/scripts/debug-raphael.sh" in VSCode settings to always get the 
# latest raphael-rs binary when debugging Raphael Extension.


set -euo pipefail

CODEX_RS_DIR=$(realpath "$(dirname "$0")/../raphael-rs")
(cd "$CODEX_RS_DIR" && cargo run --quiet --bin raphael -- "$@")