FROM ubuntu:22.04

# Set environment variables
ENV DEBIAN_FRONTEND=noninteractive

# Install dependencies (removed gcc-multilib and bpftool for ARM64 compatibility)
RUN apt-get update && apt-get install -y \
    curl \
    build-essential \
    llvm \
    clang \
    linux-headers-generic \
    linux-tools-common \
    linux-tools-generic \
    pkg-config \
    libelf-dev \
    zlib1g-dev \
    libc6-dev \
    iproute2 \
    git \
    vim \
    && rm -rf /var/lib/apt/lists/*

# Try to install bpftool from linux-tools if available
RUN apt-get update && \
    (apt-get install -y linux-hwe-6.5-tools-common || true) && \
    rm -rf /var/lib/apt/lists/*

# Install Rust
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"

# Set working directory
WORKDIR /app

# Copy project files
COPY . .

# Create target/bpf directory
RUN mkdir -p target/bpf

# Note: We'll build inside the container interactively
# rather than during image build to avoid issues

CMD ["/bin/bash"]