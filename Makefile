# Makefile for eBPF/XDP Rust project

# Compiler settings
CLANG ?= clang
LLC ?= llc
CARGO ?= cargo

# Directories
EBPF_SRC_DIR = src/ebpf
EBPF_OUT_DIR = target/bpf

# eBPF programs
EBPF_PROGRAMS = dropworld packet_counter xdp_tc_stats
EBPF_OBJECTS = $(addprefix $(EBPF_OUT_DIR)/, $(addsuffix .o, $(EBPF_PROGRAMS)))

# Compilation flags
CLANG_FLAGS = -target bpf -O2 -g -Wall -Werror
CLANG_INCLUDES = -I/usr/include -I/usr/include/x86_64-linux-gnu -I/usr/src/linux-headers-$(shell uname -r)/include

.PHONY: all clean ebpf rust help

all: ebpf rust

# Create output directory
$(EBPF_OUT_DIR):
	mkdir -p $(EBPF_OUT_DIR)

# Compile eBPF programs
$(EBPF_OUT_DIR)/%.o: $(EBPF_SRC_DIR)/%.c | $(EBPF_OUT_DIR)
	$(CLANG) $(CLANG_FLAGS) $(CLANG_INCLUDES) -c $< -o $@

# Build all eBPF programs
ebpf: $(EBPF_OBJECTS)
	@echo "eBPF programs compiled successfully"

# Build Rust userspace programs
rust:
	$(CARGO) build --release

# Clean build artifacts
clean:
	$(CARGO) clean
	rm -rf $(EBPF_OUT_DIR)

# Development build (debug)
dev: ebpf
	$(CARGO) build

# Install dependencies (Ubuntu/Debian)
install-deps:
	sudo apt-get update
	sudo apt-get install -y \
		llvm \
		clang \
		build-essential \
		linux-headers-$(shell uname -r) \
		linux-tools-$(shell uname -r) \
		linux-tools-common \
		linux-tools-generic \
		pkg-config \
		libelf-dev \
		zlib1g-dev \
		libc6-dev \
		bpftool \
		iproute2

# Help
help:
	@echo "Available targets:"
	@echo "  all         - Build both eBPF and Rust programs"
	@echo "  ebpf        - Build only eBPF programs"
	@echo "  rust        - Build only Rust programs"
	@echo "  dev         - Development build (debug)"
	@echo "  clean       - Clean build artifacts"
	@echo "  install-deps- Install required dependencies (Ubuntu/Debian)"
	@echo "  help        - Show this help message"
	@echo ""
	@echo "Usage examples:"
	@echo "  sudo ./target/release/dropworld -i eth0"
	@echo "  sudo ./target/release/packet_counter -i eth0 -t 5"
	@echo "  sudo ./target/release/xdp_tc_stats -i eth0"