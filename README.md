# Rust eBPF/XDP Implementation Project

A hands-on learning and implementation project for high-performance packet processing using eBPF (Extended Berkeley Packet Filter) and XDP (eXpress Data Path). This project implements user-space applications in Rust while creating eBPF kernel programs in C.

[日本語版 README](./README.ja.md)

## 🚀 Project Overview

This project serves as practical educational material for learning eBPF/XDP, which are powerful network processing capabilities in modern Linux kernels. Through three main programs, you can progressively learn from basic to advanced packet processing concepts.

## 📁 Project Structure

```
├── src/
│   ├── ebpf/                    # eBPF C programs
│   │   ├── dropworld.c          # Drop all packets
│   │   ├── packet_counter.c     # Packet counter
│   │   └── xdp_tc_stats.c       # XDP/TC statistics tracking
│   ├── bin/                     # Rust user-space applications
│   │   ├── dropworld.rs         # Dropworld client
│   │   ├── packet_counter.rs    # Packet counter client
│   │   └── xdp_tc_stats.rs      # XDP/TC statistics client
│   └── lib.rs                   # Common library
├── docker/                      # Docker environment
├── scripts/                     # Setup scripts
├── target/                      # Build artifacts
├── Cargo.toml                   # Rust configuration
├── Makefile                     # Build configuration
└── README.md                    # This file
```

## 🛠️ Implemented Programs

### 1. 🔥 Dropworld (`dropworld`)
**The simplest XDP program - drops all incoming packets**

- **Purpose**: Understand basic XDP operations
- **Features**: 
  - Immediately drop all received packets (XDP_DROP)
  - Program loading/unloading
  - Network interface attach/detach
- **Learning Points**: Basic XDP lifecycle

### 2. 📊 Packet Counter (`packet_counter`)
**Collect protocol-specific packet statistics**

- **Purpose**: Learn BPF maps and packet parsing
- **Features**:
  - IPv4/IPv6 protocol identification and classification
  - Per-protocol packet statistics collection
  - BPF_MAP_TYPE_PERCPU_ARRAY map usage
  - Real-time statistics display
- **Learning Points**: Packet parsing, BPF map usage

### 3. 🔄 XDP/TC Statistics Tracking (`xdp_tc_stats`)
**Bidirectional RX/TX traffic statistics**

- **Purpose**: Learn XDP/TC coordination and advanced map operations
- **Features**:
  - RX (receive/XDP) and TX (transmit/TC) statistics tracking
  - Per-IP address pair traffic analysis
  - Data sharing with BPF_MAP_TYPE_HASH maps
  - Map pinning functionality
- **Learning Points**: Bidirectional processing, hash maps, inter-program coordination

## 🖥️ Environment Requirements

### ⚠️ Important: Platform Requirements

This project uses Linux kernel-specific features (eBPF/XDP), so **Linux environment is mandatory**.

### For Non-Linux Users

#### 🐳 Method 1: Docker (Recommended)
```bash
# Easy setup
./scripts/run-docker.sh

# Or manually
docker-compose up --build -d
docker-compose exec ebpf-dev bash
```

#### 🖥️ Method 2: Virtual Machine (Multipass)
```bash
# Create and configure VM
./scripts/install-vm.sh

# Mount and use VM
multipass mount . ebpf-dev:/home/ubuntu/rust-ebpf-xdp
multipass shell ebpf-dev
cd ~/rust-ebpf-xdp
```

### For Linux Users

```bash
# Automatic setup
./scripts/setup-linux.sh

# Or manual installation
sudo apt-get install llvm clang gcc-multilib linux-headers-$(uname -r)
make install-deps
```

### Required Dependencies

**System Requirements:**
- Linux Kernel 4.18+ (with eBPF features enabled)
- LLVM/Clang 10+
- Linux headers
- libbpf

**Rust Crates:**
- `libbpf-rs`: Rust bindings for libbpf
- `libbpf-sys`: System-level libbpf bindings
- `anyhow`: Error handling
- `clap`: Command-line argument parsing
- `tokio`: Async runtime

## 🔨 Build Instructions

### Complete Build
```bash
make all
```

### Incremental Build
```bash
# eBPF programs only
make ebpf

# Rust programs only
make rust

# Development build (debug)
make dev
```

## 🚀 Usage

### Prerequisites
- **Root privileges required** (`sudo`)
- Valid network interface specification

### 1. Dropworld Program

```bash
# Basic usage
sudo ./target/release/dropworld -i eth0

# Detach
sudo ./target/release/dropworld -i eth0 --detach

# Help
./target/release/dropworld --help
```

### 2. Packet Counter

```bash
# Basic usage
sudo ./target/release/packet_counter -i eth0

# Specify display interval (5 seconds)
sudo ./target/release/packet_counter -i eth0 -t 5

# Stop program: Ctrl+C
```

### 3. XDP/TC Statistics Tracking

```bash
# Load XDP program
sudo ./target/release/xdp_tc_stats -i eth0

# Manual TC program setup in another terminal
sudo tc qdisc add dev eth0 clsact
sudo tc filter add dev eth0 egress bpf da obj target/bpf/xdp_tc_stats.o sec tc

# Cleanup
sudo tc filter del dev eth0 egress
sudo tc qdisc del dev eth0 clsact
```

## 🔍 Technical Features

### eBPF C Programs
- Linux eBPF specification compliant
- Restricted C subset usage
- Kernel verifier compatible
- Strict bounds checking implementation

### Rust User-Space
- Type-safe eBPF operations with libbpf-rs crate
- Asynchronous programming (Tokio)
- Comprehensive error handling (anyhow)
- CLI interface (clap)

### Security and Safety
- Permission checking functionality
- Interface existence verification
- Proper resource management
- Graceful shutdown handling

## 🐛 Debugging and Troubleshooting

### eBPF Program Diagnostics

```bash
# Check loaded programs
sudo bpftool prog show

# Check map contents
sudo bpftool map dump id <map_id>

# Check kernel logs
sudo cat /sys/kernel/debug/tracing/trace

# Check interfaces
ip link show
```

### Common Issues and Solutions

| Issue | Solution |
|-------|----------|
| Permission errors | Run with `sudo` for root privileges |
| Interface not found | Check valid interfaces with `ip link show` |
| Compilation errors | Reinstall dependencies |
| Load errors | Check kernel version and eBPF features |
| TC filter errors | Clear existing filters before retry |

For detailed troubleshooting, see [TROUBLESHOOTING.md](./TROUBLESHOOTING.md).

## 📚 Learning Resources

### Official Documentation
- [Linux eBPF Documentation](https://www.kernel.org/doc/html/latest/bpf/)
- [libbpf-rs Documentation](https://docs.rs/libbpf-rs/)
- [XDP Tutorial](https://github.com/xdp-project/xdp-tutorial)

### Recommended Learning Order
1. **Dropworld**: Basic XDP concepts
2. **Packet Counter**: BPF maps and packet parsing
3. **XDP/TC Stats**: Advanced map operations and bidirectional processing

## 🤝 Contributing

This project is created for educational purposes, but improvements and bug reports are welcome.

1. Fork the repository
2. Create a new branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## ⚖️ License

This project is licensed under the GPL-2.0 License. GPL compatibility is required because eBPF programs run within the Linux kernel.

See the [LICENSE](./LICENSE) file for details.

## 👨‍💻 Author

**Kazuki Kanda**
- GitHub: [@KazukiKandaKK](https://github.com/KazukiKandaKK)

## 🙏 Acknowledgments

This project was created based on the following excellent resources:

- Linux eBPF/XDP development community
- libbpf-rs project
- XDP project tutorials and documentation

---

**Enjoy your learning journey!** 🎉

If you have any questions or issues, please feel free to reach out through GitHub Issues.