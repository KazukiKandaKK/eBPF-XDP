#!/bin/bash

# Setup script for Linux environment
set -e

echo "Setting up eBPF development environment..."

# Check if running on Linux
if [[ "$OSTYPE" != "linux-gnu"* ]]; then
    echo "Error: This script must be run on Linux"
    echo "For macOS, please use Docker or a Linux VM"
    exit 1
fi

# Update package list
sudo apt-get update

# Install required packages
echo "Installing dependencies..."
sudo apt-get install -y \
    build-essential \
    llvm \
    clang \
    gcc-multilib \
    linux-headers-$(uname -r) \
    linux-tools-$(uname -r) \
    linux-tools-common \
    linux-tools-generic \
    pkg-config \
    libelf-dev \
    zlib1g-dev

# Install Rust if not present
if ! command -v cargo &> /dev/null; then
    echo "Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source ~/.cargo/env
fi

# Verify clang can find kernel headers
echo "Verifying kernel headers..."
if ! echo '#include <linux/bpf.h>' | clang -target bpf -c -x c - -o /dev/null 2>/dev/null; then
    echo "Warning: Kernel headers not found in standard location"
    echo "You may need to install linux-headers-$(uname -r)"
fi

echo "Setup complete!"
echo "You can now run: make all"