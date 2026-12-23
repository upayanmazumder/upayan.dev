#!/usr/bin/env bash
# Build the PC report client and install it atomically for the user timer.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
target="${PC_REPORT_CLIENT_BIN:-$HOME/.local/bin/pc-report-client}"

cargo build --release --locked --manifest-path "$here/Cargo.toml"
mkdir -p "$(dirname "$target")"
temporary=$(mktemp "$target.XXXXXX")
trap 'rm -f "$temporary"' EXIT
install -m 0755 "$here/target/release/pc-report-client" "$temporary"
mv -f "$temporary" "$target"
trap - EXIT
printf 'Installed %s\n' "$target"
