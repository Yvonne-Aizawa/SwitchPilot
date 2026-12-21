#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

# Allow the initial documentation-only repository until issue #1 lands.
if [[ ! -f Cargo.toml ]]; then
    sources=$(git ls-files --cached --others --exclude-standard -- '*.rs' '*/Cargo.toml' 'Cargo.lock')
    if [[ -n $sources ]]; then
        echo "Missing workspace Cargo.toml" >&2
        exit 1
    fi
    echo "No Rust workspace yet. Skipping Cargo checks."
    exit 0
fi

bash .propr/cargo.sh fmt --all -- --check
bash .propr/cargo.sh build --workspace --locked
bash .propr/cargo.sh clippy --workspace --all-targets --locked -- -D warnings
bash .propr/cargo.sh test --workspace --locked
