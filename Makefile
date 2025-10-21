# Makefile for ar-playground with xrealmacdriver integration

# Environment
LIBCLANG_PATH := /opt/homebrew/opt/llvm/lib
export LIBCLANG_PATH

# Directories
XREAL_DIR := xrealmacdriver
XREAL_BUILD_DIR := $(XREAL_DIR)/build

# Default target
.PHONY: all
all: build

# Check system dependencies
.PHONY: check-deps
check-deps:
	@echo "Checking system dependencies..."
	@echo -n "  Checking for json-c... "
	@brew list json-c >/dev/null 2>&1 && echo "✓ installed" || (echo "✗ missing" && echo "    Run: brew install json-c" && exit 1)
	@echo -n "  Checking for llvm... "
	@brew list llvm >/dev/null 2>&1 && echo "✓ installed" || (echo "✗ missing" && echo "    Run: brew install llvm" && exit 1)
	@echo -n "  Checking for cmake... "
	@command -v cmake >/dev/null 2>&1 && echo "✓ installed" || (echo "✗ missing" && echo "    Run: brew install cmake" && exit 1)
	@echo "All dependencies installed ✓"

# Install missing dependencies
.PHONY: install-deps
install-deps:
	@echo "Installing system dependencies..."
	@brew list json-c >/dev/null 2>&1 || brew install json-c
	@brew list llvm >/dev/null 2>&1 || brew install llvm
	@brew list cmake >/dev/null 2>&1 || brew install cmake
	@echo "Dependencies installed ✓"

# Initialize submodules
.PHONY: init-submodules
init-submodules:
	@echo "Initializing git submodules..."
	git submodule update --init --recursive

# Build xrealmacdriver C/C++ library
.PHONY: build-xreal
build-xreal: check-deps init-submodules
	@echo "Building xrealmacdriver..."
	mkdir -p $(XREAL_BUILD_DIR)
	cd $(XREAL_BUILD_DIR) && cmake ..
	$(MAKE) -C $(XREAL_BUILD_DIR)

# Build Rust project
.PHONY: build
build: build-xreal
	@echo "Building Rust project with LIBCLANG_PATH=$(LIBCLANG_PATH)"
	cargo build

# Build release version
.PHONY: release
release: build-xreal
	@echo "Building Rust project (release) with LIBCLANG_PATH=$(LIBCLANG_PATH)"
	cargo build --release

# Run the program
.PHONY: run
run: build
	cargo run

# Run with arguments (usage: make run-args ARGS="--test-mode")
.PHONY: run-args
run-args: build
	cargo run -- $(ARGS)

# Clean Rust build artifacts
.PHONY: clean
clean:
	cargo clean

# Clean everything including xrealmacdriver
.PHONY: clean-all
clean-all: clean
	rm -rf $(XREAL_BUILD_DIR)

# Run tests
.PHONY: test
test: build
	cargo test

# Format code
.PHONY: fmt
fmt:
	cargo fmt

# Check code without building
.PHONY: check
check: build-xreal
	cargo check

# Run clippy lints
.PHONY: clippy
clippy: build-xreal
	cargo clippy

# Show xrealmacdriver library info
.PHONY: info
info:
	@echo "xrealmacdriver build directory: $(XREAL_BUILD_DIR)"
	@echo "Libraries built:"
	@ls -lh $(XREAL_BUILD_DIR)/interface_lib/libxrealAirLibrary.a 2>/dev/null || echo "  Not built yet"
	@ls -lh $(XREAL_BUILD_DIR)/interface_lib/modules/Fusion/Fusion/libFusion.a 2>/dev/null || echo "  Not built yet"
	@ls -lh $(XREAL_BUILD_DIR)/interface_lib/modules/hidapi/src/mac/libhidapi.dylib 2>/dev/null || echo "  Not built yet"

# Rebuild everything from scratch
.PHONY: rebuild
rebuild: clean-all all

.PHONY: help
help:
	@echo "Available targets:"
	@echo ""
	@echo "Setup & Dependencies:"
	@echo "  check-deps   - Check if all system dependencies are installed"
	@echo "  install-deps - Install missing system dependencies (json-c, llvm, cmake)"
	@echo ""
	@echo "Build Targets:"
	@echo "  all          - Build everything (default)"
	@echo "  build        - Build debug version"
	@echo "  release      - Build release version"
	@echo "  rebuild      - Clean and rebuild everything"
	@echo ""
	@echo "Run & Test:"
	@echo "  run          - Build and run the program"
	@echo "  run-args     - Build and run with arguments (ARGS=\"...\")"
	@echo "  test         - Run tests"
	@echo ""
	@echo "Code Quality:"
	@echo "  check        - Check code without building"
	@echo "  clippy       - Run clippy lints"
	@echo "  fmt          - Format code"
	@echo ""
	@echo "Maintenance:"
	@echo "  clean        - Clean Rust artifacts"
	@echo "  clean-all    - Clean everything including xrealmacdriver"
	@echo "  info         - Show build information"
	@echo "  help         - Show this help message"
	@echo ""
	@echo "Required Dependencies:"
	@echo "  - json-c:      Brew package for JSON parsing (xrealmacdriver)"
	@echo "  - llvm:        Provides libclang.dylib (required for bindgen)"
	@echo "  - cmake:       Build system for xrealmacdriver"
	@echo "  - hidapi:      Provided by xrealmacdriver submodule"
	@echo "  - Fusion:      Provided by xrealmacdriver submodule"
