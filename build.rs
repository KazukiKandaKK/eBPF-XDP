use libbpf_cargo::SkeletonBuilder;
use std::env;
use std::path::PathBuf;

const EBPF_SRC: &str = "src/ebpf";

fn main() {
    let mut out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR must be set"));
    out_dir.push("bpf");
    std::fs::create_dir_all(&out_dir).unwrap();

    // Build each eBPF program
    let programs = ["dropworld", "packet_counter", "xdp_tc_stats"];
    
    for program in &programs {
        let src_path = format!("{}/{}.c", EBPF_SRC, program);
        let out_path = out_dir.join(format!("{}.o", program));
        
        println!("cargo:rerun-if-changed={}", src_path);
        
        // For now, we'll just copy the source files and expect manual compilation
        // In a full implementation, you would use clang to compile here
        println!("cargo:warning=Manual compilation required for eBPF programs");
        println!("cargo:warning=Run: clang -target bpf -O2 -c {} -o target/bpf/{}.o", src_path, program);
    }
    
    // Create target/bpf directory
    let target_bpf = PathBuf::from("target/bpf");
    std::fs::create_dir_all(&target_bpf).unwrap();
}