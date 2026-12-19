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

# Render every examples/NAME.json to examples/NAME.png
examples:
    cargo build --locked
    @set -e; for input in examples/*.json; do \
        case "$input" in examples/lenovo-*) theme=dark ;; *) theme=default ;; esac; \
        output="${input%.json}.png"; \
        target/debug/netdiagram "$input" -o "$output" --theme "$theme"; \
        echo "$output"; \
    done

# Delete Rust build artifacts and the rendered example PNGs
clean:
    cargo clean
    rm -f examples/*.png
