use anyhow::Result;
use clap::{Arg, Command};
use rust_ebpf_xdp::EbpfLoader;
use std::process;
use tokio::signal;

#[tokio::main]
async fn main() -> Result<()> {
    let matches = Command::new("dropworld")
        .about("Simple XDP program that drops all packets")
        .arg(
            Arg::new("interface")
                .short('i')
                .long("interface")
                .value_name("INTERFACE")
                .help("Network interface to attach to")
                .required(true),
        )
        .arg(
            Arg::new("detach")
                .short('d')
                .long("detach")
                .action(clap::ArgAction::SetTrue)
                .help("Detach the XDP program and exit"),
        )
        .get_matches();

    let interface = matches.get_one::<String>("interface").unwrap();
    let should_detach = matches.get_flag("detach");

    if should_detach {
        let loader = EbpfLoader::new("target/bpf/dropworld.o")?;
        loader.detach_xdp(interface)?;
        return Ok(());
    }

    // Check if running as root
    if unsafe { libc::geteuid() } != 0 {
        eprintln!("This program must be run as root");
        process::exit(1);
    }

    let mut loader = EbpfLoader::new("target/bpf/dropworld.o")?;
    loader.attach_xdp(interface, "dropworld")?;

    println!("Dropworld XDP program loaded on interface {}.", interface);
    println!("All packets will be dropped. Press Ctrl+C to exit and detach.");

    // Wait for Ctrl+C
    signal::ctrl_c().await?;

    loader.detach_xdp(interface)?;
    println!("Program detached and exiting.");

    Ok(())
}