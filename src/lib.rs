use anyhow::{Context, Result};
use libbpf_rs::{MapCore, MapFlags, Object, ObjectBuilder};
use std::path::Path;

pub struct EbpfLoader {
    object: Object,
}

impl EbpfLoader {
    pub fn new<P: AsRef<Path>>(ebpf_obj_path: P) -> Result<Self> {
        let object = ObjectBuilder::default()
            .open_file(ebpf_obj_path)?
            .load()?;
        
        Ok(Self { object })
    }
    
    pub fn attach_xdp(&mut self, interface: &str, program_name: &str) -> Result<()> {
        let program = self.object
            .progs_mut()
            .find(|p| p.name() == program_name)
            .context("Failed to find program")?;
        
        let _link = program
            .attach_xdp(get_interface_index(interface)?)
            .context("Failed to attach XDP program")?;
        
        println!("Successfully attached {} to interface {}", program_name, interface);
        Ok(())
    }
    
    pub fn get_map(&self, map_name: &str) -> Result<libbpf_rs::Map> {
        self.object
            .maps()
            .find(|m| m.name() == map_name)
            .context("Failed to find map")
    }
    
    pub fn detach_xdp(&self, interface: &str) -> Result<()> {
        // Note: In practice, XDP programs are typically detached by
        // simply dropping the Link object or attaching a new program
        println!("XDP program detachment requested for interface {}", interface);
        println!("Note: Automatic detachment occurs when program exits or new program is attached");
        Ok(())
    }
}

fn get_interface_index(interface: &str) -> Result<i32> {
    use std::ffi::CString;
    
    let c_interface = CString::new(interface)?;
    let ifindex = unsafe { libc::if_nametoindex(c_interface.as_ptr()) };
    
    if ifindex == 0 {
        anyhow::bail!("Interface {} not found", interface);
    }
    
    Ok(ifindex as i32)
}

pub fn read_percpu_array_map<T>(map: &libbpf_rs::Map, key: &[u8]) -> Result<Vec<T>> 
where
    T: Copy + Default,
{
    let num_cpus = libbpf_rs::num_possible_cpus()?;
    let mut values = vec![T::default(); num_cpus];
    
    map.lookup_percpu(key, MapFlags::empty())?
        .context("Key not found in map")?
        .iter()
        .enumerate()
        .for_each(|(i, value)| {
            if i < values.len() {
                // Safety: T is Copy and we're reading the right size
                unsafe {
                    std::ptr::copy_nonoverlapping(
                        value.as_ptr(),
                        &mut values[i] as *mut T as *mut u8,
                        std::mem::size_of::<T>(),
                    );
                }
            }
        });
    
    Ok(values)
}

pub fn sum_percpu_values<T>(values: &[T]) -> T 
where
    T: Copy + Default + std::ops::Add<Output = T>,
{
    values.iter().fold(T::default(), |acc, &val| acc + val)
}