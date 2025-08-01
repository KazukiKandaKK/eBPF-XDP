use anyhow::Result;
use clap::{Arg, Command};
use rust_ebpf_xdp::{EbpfLoader, read_percpu_array_map, sum_percpu_values};
use std::collections::HashMap;
use std::process;
use std::time::Duration;
use tokio::{signal, time};

// Protocol constants
const PROTOCOL_NAMES: &[(u8, &str)] = &[
    (0, "HOPOPT"),
    (1, "ICMP"),
    (2, "IGMP"),
    (6, "TCP"),
    (17, "UDP"),
    (41, "IPv6"),
    (43, "IPv6-Route"),
    (44, "IPv6-Frag"),
    (58, "ICMPv6"),
    (59, "IPv6-NoNxt"),
    (60, "IPv6-Opts"),
    (132, "SCTP"),
];

fn get_protocol_name(proto: u8) -> String {
    PROTOCOL_NAMES
        .iter()
        .find(|(p, _)| *p == proto)
        .map(|(_, name)| name.to_string())
        .unwrap_or_else(|| format!("Unknown({})", proto))
}

#[tokio::main]
async fn main() -> Result<()> {
    let matches = Command::new("packet_counter")
        .about("XDP program that counts packets by protocol")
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
        .arg(
            Arg::new("interval")
                .short('t')
                .long("interval")
                .value_name("SECONDS")
                .help("Statistics display interval in seconds")
                .default_value("2"),
        )
        .get_matches();

    let interface = matches.get_one::<String>("interface").unwrap();
    let should_detach = matches.get_flag("detach");
    let interval: u64 = matches.get_one::<String>("interval").unwrap().parse()?;

    if should_detach {
        let loader = EbpfLoader::new("target/bpf/packet_counter.o")?;
        loader.detach_xdp(interface)?;
        return Ok(());
    }

    // Check if running as root
    if unsafe { libc::geteuid() } != 0 {
        eprintln!("This program must be run as root");
        process::exit(1);
    }

    let mut loader = EbpfLoader::new("target/bpf/packet_counter.o")?;
    loader.attach_xdp(interface, "packet_counter")?;

    let map = loader.get_map("packet_count_map")?;

    println!("Packet counter XDP program loaded on interface {}.", interface);
    println!("Displaying statistics every {} seconds. Press Ctrl+C to exit.", interval);

    let mut prev_counts: HashMap<u32, u64> = HashMap::new();
    let mut stats_timer = time::interval(Duration::from_secs(interval));

    loop {
        tokio::select! {
            _ = signal::ctrl_c() => {
                loader.detach_xdp(interface)?;
                println!("\nProgram detached and exiting.");
                break;
            }
            _ = stats_timer.tick() => {
                println!("\n--- Packet Statistics ---");
                
                let mut total_new_packets = 0u64;
                
                // Iterate through protocol numbers 0-255
                for protocol in 0u32..256u32 {
                    let key = protocol.to_ne_bytes();
                    
                    if let Ok(values) = read_percpu_array_map::<u64>(&map, &key) {
                        let total_count = sum_percpu_values(&values);
                        
                        if total_count > 0 {
                            let prev_count = prev_counts.get(&protocol).copied().unwrap_or(0);
                            let new_packets = total_count.saturating_sub(prev_count);
                            
                            if new_packets > 0 {
                                println!(
                                    "Protocol {}: {} packets ({} total)",
                                    get_protocol_name(protocol as u8),
                                    new_packets,
                                    total_count
                                );
                                total_new_packets += new_packets;
                            }
                            
                            prev_counts.insert(protocol, total_count);
                        }
                    }
                }
                
                if total_new_packets == 0 {
                    println!("No new packets received in the last {} seconds", interval);
                } else {
                    println!("Total new packets: {}", total_new_packets);
                }
            }
        }
    }

    Ok(())
}