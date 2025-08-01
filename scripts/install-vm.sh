#!/bin/bash

# Script to create a Linux VM for eBPF development (using multipass)
set -e

VM_NAME="ebpf-dev"
VM_CPUS="2"
VM_MEMORY="4G"
VM_DISK="20G"

echo "Creating Linux VM for eBPF development..."

# Check if multipass is available
if ! command -v multipass &> /dev/null; then
    echo "Multipass not found. Please install it first:"
    echo "brew install --cask multipass"
    exit 1
fi

# Create the VM
echo "Creating VM: $VM_NAME"
multipass launch ubuntu:22.04 \
    --name $VM_NAME \
    --cpus $VM_CPUS \
    --memory $VM_MEMORY \
    --disk $VM_DISK

# Wait for VM to be ready
echo "Waiting for VM to be ready..."
sleep 10

# Install dependencies in the VM
echo "Installing dependencies in VM..."
multipass exec $VM_NAME -- sudo apt-get update
multipass exec $VM_NAME -- sudo apt-get install -y \
    build-essential \
    llvm \
    clang \
    gcc-multilib \
    linux-headers-generic \
    linux-tools-common \
    linux-tools-generic \
    pkg-config \
    libelf-dev \
    zlib1g-dev \
    curl \
    git

# Install Rust in the VM
echo "Installing Rust in VM..."
multipass exec $VM_NAME -- bash -c 'curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y'

echo "VM setup complete!"
echo ""
echo "To use the VM:"
echo "1. Mount your project: multipass mount . $VM_NAME:/home/ubuntu/rust-ebpf-xdp"
echo "2. Shell into VM: multipass shell $VM_NAME"
echo "3. Navigate to project: cd ~/rust-ebpf-xdp"
echo "4. Build: make all"
echo ""
echo "To clean up: multipass delete $VM_NAME --purge"