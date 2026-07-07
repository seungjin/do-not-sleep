default:
    @just --list

# Build the project in debug mode
build:
    cargo build

# Build the project in release mode
release:
    cargo build --release

# Run the project
run *args:
    cargo run -- {{args}}

# Check the code for compile errors
check:
    cargo check

# Run tests
test:
    cargo test

# Run Clippy lints
lint:
    cargo clippy --all-targets --all-features -- -D warnings

# Format the code
fmt:
    cargo fmt --all
