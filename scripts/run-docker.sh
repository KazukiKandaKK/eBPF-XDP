#!/bin/bash

# Script to run the eBPF development environment in Docker
set -e

echo "Starting eBPF development environment..."

# Check if Docker is running
if ! docker info >/dev/null 2>&1; then
    echo "Error: Docker is not running. Please start Docker first."
    exit 1
fi

# Build and run the container
echo "Building Docker image..."
docker-compose up --build -d

echo "Entering development container..."
docker-compose exec ebpf-dev bash

echo "To clean up when done, run: docker-compose down"