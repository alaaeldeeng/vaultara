# Default task
default: check

# Check all crates
check:
    cargo check
    cargo check -p vaultara-types
    cargo check -p vaultara-sdk
    cargo check -p vaultara-sdk-nodejs
    cargo check -p vaultara-plugin-sdk

# Run clippy on all crates
clippy:
    cargo clippy
    cargo clippy -p vaultara-types
    cargo clippy -p vaultara-sdk
    cargo clippy -p vaultara-sdk-nodejs
    cargo clippy -p vaultara-plugin-sdk

# Fix clippy warnings
clippy-fix:
    cargo clippy --fix --allow-dirty --allow-staged
    cargo clippy -p vaultara-types --fix --allow-dirty --allow-staged
    cargo clippy -p vaultara-sdk --fix --allow-dirty --allow-staged
    cargo clippy -p vaultara-sdk-nodejs --fix --allow-dirty --allow-staged
    cargo clippy -p vaultara-plugin-sdk --fix --allow-dirty --allow-staged

# Run tests
test:
    cargo test
    cargo test -p vaultara-types
    cargo test -p vaultara-sdk
    cargo test -p vaultara-sdk-nodejs
    cargo test -p vaultara-plugin-sdk

# Format code
fmt:
    cargo fmt

# Check format
fmt-check:
    cargo fmt -- --check

# Build release
build-release:
    cargo build --release

# Build all crates
build-all:
    cargo build --all

# Build Docker image
docker-build tag="latest":
    docker build -t ghcr.io/rustlanges/vaultara:{{tag}} .

# Push Docker image
docker-push tag="latest":
    docker push ghcr.io/rustlanges/vaultara:{{tag}}

# Build and push Docker image
docker-release tag="latest": (docker-build tag) (docker-push tag)

# Build example plugins
build-plugins:
    cd examples/plugins/geo-restriction && cargo build --release
    cd examples/plugins/audit-logger && cargo build --release

# Test example plugins
test-plugins:
    cd examples/plugins/geo-restriction && cargo test
    cd examples/plugins/audit-logger && cargo test

# Run database migrations
migrate:
    sqlx migrate run

# Generate CHANGELOG using git-cliff
changelog:
    git cliff -o CHANGELOG.md

# Generate CHANGELOG for a specific tag
changelog-tag tag:
    git cliff --tag {{tag}} -o CHANGELOG.md

# Run the server in development mode
dev:
    cargo run

# Run the server in release mode
run:
    cargo run --release

# Clean all build artifacts
clean:
    cargo clean

# Publish SDK crates to crates.io (requires CARGO_REGISTRY_TOKEN)
publish-sdk:
    cargo publish -p vaultara-types
    sleep 30
    cargo publish -p vaultara-plugin-sdk
    sleep 30
    cargo publish -p vaultara-sdk
