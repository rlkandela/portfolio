wasm_crates := "-p domain -p application -p infra-cloudflare -p workers"
export CARGO_TERM_COLOR := "always"
export CLICOLOR_FORCE := "1"

# List recipes
default:
    @just --list

# Check the whole backend natively and the Workers crates on wasm32
[working-directory('backend')]
check:
    cargo check --workspace
    cargo check {{ wasm_crates }} --target wasm32-unknown-unknown

# Check the xtask secrets
[working-directory('backend')]
check-secrets-xtask:
    secretspec check --profile xtask

# Run clippy natively and on wasm32
[working-directory('backend')]
lint:
    cargo clippy --workspace -- -D warnings
    cargo clippy {{ wasm_crates }} --target wasm32-unknown-unknown -- -D warnings

# Format Rust code
[working-directory('backend')]
fmt-backend:
    cargo fmt --all

# Check Rust code format
[working-directory('backend')]
fmt-check-backend:
    cargo fmt --all --check

# Run backend tests
[working-directory('backend')]
test:
    cargo test --workspace

# Run the native adapter (tokio + axum) on localhost:3000
[working-directory('backend')]
dev-native:
    cargo run -p native

# Run the xtask cli
[no-exit-message]
[working-directory('backend')]
xtask *args:
    @if [ -t 1 ]; then export CARGO_TERM_COLOR=always CLICOLOR_FORCE=1; fi; secretspec run --profile xtask -- cargo xtask {{ args }}

# Run the Worker locally with wrangler (localhost:8787)
[working-directory('backend/apps/workers')]
dev-worker:
    bunx wrangler dev

[private]
[working-directory('web')]
check-bun-version:
    #!/usr/bin/env bash
    set -euo pipefail
    expected="$(bun --print 'require("./package.json").packageManager')"
    expected="${expected#bun@}"
    current="$(bun --version)"
    if [[ "$current" != "$expected" ]]; then
        echo "Expected bun $expected, but found $current" >&2
        exit 1
    fi

# Format web code
[working-directory('web')]
fmt-web: check-bun-version
    bunx prettier --write --list-different .

# Check web code format
[working-directory('web')]
fmt-check-web: check-bun-version
    bunx prettier --check .

# Run the web development server
[working-directory('web')]
dev-web: check-bun-version
    bun run dev

# Build and deploy the web to Cloudflare (rlkandela.com)
[working-directory('web')]
deploy-web: check-bun-version
    bunx wrangler deploy

# Run all formatters
fmt: fmt-backend fmt-web
