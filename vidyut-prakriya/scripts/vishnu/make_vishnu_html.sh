#!/usr/bin/env sh
# Generates www/vishnu.html from vishnu-output.csv, which is beside this script.
#
# The generator is the Rust example `make_vishnu_html.rs`, also beside this script (it needs the
# crate's compact encoding of an expression and its transliteration). See the top of that file
# for the CSV columns and the options. It also copies the page to www-release/vishnu.html.
#
# Usage (from anywhere):
#
#     scripts/vishnu/make_vishnu_html.sh
#     scripts/vishnu/make_vishnu_html.sh --start 501 --end 1000 --output www/vishnu2.html
set -eu
cd "$(dirname "$0")/../.."
exec cargo run --release --example make_vishnu_html -- "$@"
