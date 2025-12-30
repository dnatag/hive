# Test all tests (unit + integration)
test-all:
    cargo test --all

# Run only unit tests (tests in src/)
test-unit:
    cargo test --lib

# Run only integration tests (tests in tests/ directory)
test-integration:
    cargo test --test '*'

# Build the project in debug mode
build:
    cargo build

# Build the project in release mode
build-release:
    cargo build --release

# Clean build artifacts
clean:
    cargo clean

# Default recipe - show help
default:
    @echo "Available recipes:"
    @echo "  test-all         - Run all tests"
    @echo "  test-unit        - Run unit tests"
    @echo "  test-integration - Run integration tests"
    @echo "  build            - Debug build"
    @echo "  build-release    - Release build"
    @echo "  clean            - Remove build artifacts"
