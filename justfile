# rubo4e justfile
# Install just: cargo install just  (or brew install just on macOS)

# Default: list available recipes
default:
    @just --list

# Print the committed schema snapshot's tag (the directory name under
# `generator/schemas/`, the single source; `tests/pinned_tag.rs` enforces it).
[private]
pinned-tag:
    #!/usr/bin/env bash
    set -euo pipefail
    tags="$(cd generator/schemas && ls -d v*/ 2>/dev/null | tr -d / | tr '\n' ' ')"
    count="$(echo $tags | wc -w | tr -d ' ')"
    if [ "$count" -ne 1 ]; then
        echo "expected exactly one snapshot under generator/schemas/, found: ${tags:-none}" >&2
        exit 1
    fi
    printf '%s' "$(echo $tags)"

# Generate Rust code from the committed schema snapshot, or from an explicit tag.
generate version="":
    #!/usr/bin/env bash
    set -euo pipefail
    tag="{{ version }}"
    [[ -n "$tag" ]] || tag="$(just pinned-tag)"
    cargo run -p bo4e-generator -- --schema-version "$tag"
    cargo fmt --all
    git diff --stat -- src/generated/

# Download a BO4E JSON Schema release snapshot into generator/schemas/<TAG>/
# Usage: just download-schemas v202607.1.0
download-schemas version:
    bash scripts/download_schemas.sh "{{ version }}"

# Run all tests across the full workspace
test:
    cargo test --workspace

# Run tests with all features enabled
test-all:
    cargo test --workspace --all-features

# Run tests with no default features
test-minimal:
    cargo test --workspace --no-default-features

# Run tests with no default features but versioned schemas enabled (catches struct definition regressions)
test-minimal-versioned:
    cargo test --workspace --no-default-features --features versioned

# Test the `String` fallback field types (`time`/`decimal` off), which
# `--all-features` never compiles.
test-schema-fallback:
    cargo test --workspace --no-default-features --features versioned,json,schemars,utoipa

# Test with the features of dependencies that another crate in the build can turn on.
test-foreign-features:
    cargo test --all-features --features serde_json/arbitrary_precision,serde_json/preserve_order,rust_decimal/serde-float --lib --tests

# Have BO4E-python write its documents again, and read the ones rubo4e writes.
# Needs uv and network; the version is the one of the committed schema snapshot.
compat-python:
    #!/usr/bin/env bash
    set -euo pipefail
    tag="$(just pinned-tag)"
    python=(uv run --no-project --with "bo4e==${tag#v}" python)
    "${python[@]}" tests/compat/generate/python.py tests/compat/python
    "${python[@]}" tests/compat/generate/python_types.py tests/compat/python
    git diff --exit-code -- tests/compat/python
    cargo test --all-features --test compat
    "${python[@]}" tests/compat/generate/python_types.py --read target/tmp/types.json

# Clippy with all features, deny all warnings
lint:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

# Lint each feature alone and in realistic combinations; `--all-features` hides
# dead code and features that do not build on their own.
lint-features:
    #!/usr/bin/env bash
    set -euo pipefail
    combos=(
        # Each feature on its own — `time` alone once failed to build outright.
        "serde" "json" "time" "decimal" "builder" "validate" "schemars"
        "utoipa" "identifiers" "versioned"
        # Realistic combinations.
        "versioned,json"
        # The two the timeseries module lives under: `time` alone gives the
        # timeline walk, `decimal` adds the interval length and the aggregates.
        "versioned,time"
        "versioned,time,decimal"
        "versioned,json,time,decimal"
        "versioned,validate"
        # The combination the cross-field validators actually run under: their
        # bodies are cfg-ed on decimal/time and compile away without them.
        "versioned,validate,decimal,time"
        "versioned,builder,validate"
        "versioned,json,schemars,utoipa"
        "json,time,decimal,builder,validate,schemars,utoipa"
    )
    for f in "${combos[@]}"; do
        echo "==> --no-default-features --features $f"
        RUSTFLAGS="-D warnings" cargo check --workspace --all-targets \
            --no-default-features --features "$f"
    done
    echo "All feature combinations compile without warnings."

# Rustdoc build with broken intra-doc links denied
check-docs:
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features

# Verify the crate still builds on its declared MSRV (Cargo.toml rust-version)
check-msrv:
    #!/usr/bin/env bash
    set -euo pipefail
    msrv="$(sed -n 's/^rust-version *= *"\(.*\)"/\1/p' Cargo.toml | head -1)"
    echo "Declared MSRV: $msrv"
    rustup toolchain install "$msrv" --profile minimal
    cargo "+$msrv" check --workspace --all-features

# Guard against runaway code generation
check-codegen-size:
    bash scripts/check_codegen_size.sh

# ─── Documentation site (site/, built with Zola) ─────────────────────────────

# Serve the site locally with live reload
site-serve:
    cd site && zola serve

# Build the site and verify every internal link resolves
site-build:
    cd site && zola check --skip-external-links && zola build

# Build the site and check external links too (slow; needs network)
site-check-links:
    cd site && zola check

# Format check
fmt-check:
    cargo fmt --all -- --check

# Apply formatting
fmt:
    cargo fmt --all

# The checks of .github/workflows/ci.yml, except those that need the network or a
# second toolchain: `check-msrv`, `compat-python` and the publish dry-run.
ci: fmt-check lint lint-features check-strict check-fuzz check-docs test-all test-minimal test-minimal-versioned test-schema-fallback test-foreign-features check-docs-examples check-codegen-size check-docs-drift site-build deny-check
    @echo "All CI checks passed."

# Fail if regenerating changes src/generated/ (compares against a snapshot, so
# other uncommitted edits do not matter).
check-docs-drift:
    #!/usr/bin/env bash
    set -euo pipefail
    snapshot="$(mktemp -d)"
    trap 'rm -rf "$snapshot"' EXIT
    cp -R src/generated "$snapshot/before"
    cargo run -p bo4e-generator -- --schema-version "$(just pinned-tag)"
    cargo fmt --all
    if diff -rq "$snapshot/before" src/generated >/dev/null; then
        echo "src/generated/ is in sync with the generator."
    else
        echo "DRIFT: regenerating changed src/generated/. Review and commit the update:"
        diff -ru "$snapshot/before" src/generated || true
        exit 1
    fi

# Run cargo-deny over both lock files with every feature on, as CI does.
deny-check:
    cargo deny --workspace --all-features check
    cargo deny --manifest-path fuzz/Cargo.toml --all-features check advisories

# List what the public API lost since a published version, for the CHANGELOG.
# Needs cargo-public-api and a nightly toolchain. Usage: just api-removals 0.17.0
api-removals version:
    cargo public-api --all-features -sss diff "{{ version }}" \
        | sed -n '/^Removed items/,/^Added items/p' | grep '^-' | sort -u || echo "nothing removed"

# Run every fuzz target for SECONDS each, as the manually started CI job does (nightly toolchain)
fuzz seconds="60":
    #!/usr/bin/env bash
    set -euo pipefail
    for f in fuzz/fuzz_targets/*.rs; do
        cargo +nightly fuzz run "$(basename "$f" .rs)" -- -max_total_time={{ seconds }}
    done

# Type-check the fuzz targets (`fuzz/` is its own workspace; no nightly needed).
check-fuzz:
    cd fuzz && cargo check --all-targets

# Check with RUSTFLAGS=-D warnings (catches broken examples / cfg-gated items)
check-strict:
    RUSTFLAGS="-D warnings" cargo check --workspace --all-targets --all-features

# Compile and run docs-backed usage examples (single build, all example features)
check-docs-examples:
    cargo build --examples --all-features
    cargo run --example serialize --features versioned,json,decimal
    cargo run --example builder --features versioned,builder,json,decimal

