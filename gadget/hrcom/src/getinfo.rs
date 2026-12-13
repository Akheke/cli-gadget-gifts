use std::thread;
use std::time::Duration;
use sysinfo::{Components, Disks, Networks, System};

pub fn start(measure_cpu: bool) -> Result<System, sysinfo::Error> {
    let mut sys = System::new_all()?;
    if measure_cpu {
        thread::sleep(Duration::from_millis(500));
        sys.refresh_cpu_usage();
    }
    Ok(sys)
}

pub type OsInfo = (
    Result<String, sysinfo::Error>, //os_name
    Result<String, sysinfo::Error>, //kernel_version
    Result<String, sysinfo::Error>, //host_name
    Result<u64, sysinfo::Error>,    //uptime
);

pub fn get_os_info() -> OsInfo {
    let os_name = System::name();
    let kernel_version = System::kernel_version();
    let host_name = System::host_name();
    let uptime_secs = System::uptime();

    (os_name, kernel_version, host_name, uptime_secs)
}

pub fn get_mem_info(
    sys: &System,
) -> (
    u64,         //total_memory
    u64,         //used_memory
    Option<f64>, //memory_usage_per
) {
    let total_memory = sys.total_memory();
    let used_memory = sys.used_memory();
    let memory_usage_percent = if total_memory > 0 {
        Some(used_memory as f64 / total_memory as f64 * 100.0)
    } else {
        None
    };
    (total_memory, used_memory, memory_usage_percent)
}

pub fn get_cpu_info(
    sys: &System,
) -> (
    f32,   //cpu_usage
    usize, //cpu_count
) {
    let cpu_usage = sys.global_cpu_usage();
    let cpu_count = sys.cpus().len();
    (cpu_usage, cpu_count)
}

pub type DiskInfo = (String, String, u64, u64, Option<u64>, Option<f64>);

pub fn get_disk_info() -> Result<Vec<DiskInfo>, sysinfo::Error> {
    let mut info = Vec::new();
    let disks = Disks::new_with_refreshed_list()?;
    for disk in &disks {
        let name = disk.name().to_string_lossy().into_owned();
        let mount_point = disk.mount_point().to_string_lossy().into_owned();
        let total_space = disk.total_space();
        let available_space = disk.available_space();
        let used_space = total_space.checked_sub(available_space);

        let usage_percent = match used_space {
            Some(used) if total_space > 0 => Some(used as f64 / total_space as f64 * 100.0),
            _ => None,
        };
        info.push((
            name,
            mount_point,
            total_space,
            available_space,
            used_space,
            usage_percent,
        ));
    }
    Ok(info)
}

pub fn get_process_info(sys: &System) -> Result<Vec<(u32, String, u64)>, sysinfo::Error> {
    let mut info: Vec<(u32, String, u64)> = Vec::new();
    for (pid, process) in sys.processes() {
        info.push((
            pid.as_u32(),
            String::from(process.name().to_string_lossy()),
            process.memory(),
        ));
    }
    Ok(info)
}

pub fn get_network_info() -> Result<Vec<(String, u64, u64)>, sysinfo::Error> {
    let mut info: Vec<(String, u64, u64)> = Vec::new();
    let networks = Networks::new_with_refreshed_list()?;
    for (interface, data) in &networks {
        info.push((
            interface.to_string_lossy().into_owned(),
            data.total_received(),
            data.total_transmitted(),
        ));
    }
    Ok(info)
}

pub fn get_component_info() -> Result<Vec<(String, Option<f32>)>, sysinfo::Error> {
    let mut info: Vec<(String, Option<f32>)> = Vec::new();
    let components = Components::new_with_refreshed_list()?;
    for component in &components {
        let label = component.label();
        if let Some(temperature) = component.temperature() {
            info.push((label.to_string(), Some(temperature)));
        } else {
            info.push((label.to_string(), None));
        }
    }
    Ok(info)
}
