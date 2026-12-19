# List the recipes
default:
    @just --list

# Check formatting and run clippy with warnings as errors
lint:
    cargo fmt --check
    cargo clippy --all-targets --locked -- -D warnings

# Run all tests
test:
    cargo test --locked

# Build the release binary
build:
    cargo build --release --locked

# Lint, test, then install netdiagram into Cargo's bin directory (usually ~/.cargo/bin)
deploy: lint test
    cargo install --path . --locked
