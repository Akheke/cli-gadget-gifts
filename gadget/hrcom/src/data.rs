use serde::Serialize;
use std::cmp::Reverse;

static ERR_OUTPUT: &str = "N/A";
/// Thresholds are inclusive. Disk usage measures capacity, not I/O activity.
#[derive(Debug, PartialEq, Serialize)]
pub enum Metric {
    CpuPercent,
    MemoryPercent,
    DiskPercent(String),        // mount point
    TemperatureCelsius(String), // sensor label
}

impl Metric {
    fn threshold(&self) -> f64 {
        match self {
            Self::CpuPercent => 85.0,
            Self::MemoryPercent => 85.0,
            Self::DiskPercent(_) => 90.0,
            Self::TemperatureCelsius(_) => 80.0,
        }
    }

    fn check(self, value: f64, warnings: &mut Vec<LoadWarning>) -> Status {
        if !value.is_finite() {
            return Status::Error;
        }
        let threshold = self.threshold();
        if value >= threshold {
            warnings.push(LoadWarning {
                metric: self,
                value,
                threshold,
            });
            Status::Warning
        } else {
            Status::Success
        }
    }
}

#[derive(Debug, PartialEq, Serialize)]
pub struct LoadWarning {
    pub metric: Metric,
    pub value: f64,
    pub threshold: f64,
}

#[derive(Serialize, PartialEq)]
pub enum Status {
    #[serde(rename = "SUCCESS")]
    Success,
    Warning,
    Error,
}
#[derive(Serialize)]
pub struct Section {
    pub label: String,
    pub data: Vec<(String, String, Status)>,
}

pub fn add_os_info(
    output: &mut Vec<Section>,
    errors: &mut Vec<(String, String)>, //name, err
    verbose: bool,
    os_name: Result<String, sysinfo::Error>,        //os_name
    kernel_version: Result<String, sysinfo::Error>, //kernel_version
    host_name: Result<String, sysinfo::Error>,      //host_name
    uptime: Result<u64, sysinfo::Error>,            //uptime
) {
    let uptime_name = "uptime_seconds";
    let mut data: Vec<(String, String, Status)>;
    if verbose {
        data = Vec::with_capacity(4);
        for (result, name) in [os_name, kernel_version, host_name].into_iter().zip([
            "os_name",
            "kernel_version",
            "host_name",
        ]) {
            match result {
                Ok(v) => {
                    data.push((name.to_string(), v, Status::Success));
                }
                Err(e) => {
                    data.push((name.to_string(), ERR_OUTPUT.to_string(), Status::Error));
                    errors.push(("os_info: ".to_string() + name, e.to_string()));
                }
            }
        }
    } else {
        data = Vec::with_capacity(1);
    }
    match uptime {
        Ok(v) => {
            data.push((uptime_name.to_string(), v.to_string(), Status::Success));
        }
        Err(e) => {
            data.push((
                uptime_name.to_string(),
                ERR_OUTPUT.to_string(),
                Status::Error,
            ));
            errors.push((format!("os_info: {uptime_name}"), e.to_string()));
        }
    }
    output.push(Section {
        label: "os info".to_string(),
        data,
    });
}

pub fn add_mem_info(
    output: &mut Vec<Section>,
    warnings: &mut Vec<LoadWarning>,
    verbose: bool,
    total_memory: u64,
    used_memory: u64,
    memory_usage_per: Option<f64>,
) {
    let mut data: Vec<(String, String, Status)>;
    if verbose {
        data = Vec::with_capacity(3);
        for (result, name) in [total_memory, used_memory]
            .into_iter()
            .zip(["total_memory_bytes", "used_memory_bytes"])
        {
            data.push((name.to_string(), result.to_string(), Status::Success));
        }
    } else {
        data = Vec::with_capacity(3);
    }

    match memory_usage_per {
        Some(value) => {
            data.push((
                "memory_usage_percent".to_string(),
                format!("{value:.2}"),
                Metric::MemoryPercent.check(value, warnings),
            ));
        }
        None => {
            data.push((
                "memory_usage_percent".to_string(),
                ERR_OUTPUT.to_string(),
                Status::Error,
            ));
        }
    }

    output.push(Section {
        label: "memory info".to_string(),
        data,
    });
}

pub fn add_cpu_info(
    output: &mut Vec<Section>,
    warnings: &mut Vec<LoadWarning>,
    verbose: bool,
    cpu_usage: f32,
    cpu_count: usize,
) {
    let mut data: Vec<(String, String, Status)>;
    if verbose {
        data = Vec::with_capacity(2);
        data.push((
            "cpu_core_count_cores".to_string(),
            cpu_count.to_string(),
            Status::Success,
        ));
    } else {
        data = Vec::with_capacity(1);
    }
    data.push((
        "cpu_usage_percent".to_string(),
        cpu_usage.to_string(),
        Metric::CpuPercent.check(cpu_usage.into(), warnings),
    ));

    output.push(Section {
        label: "cpu info".to_string(),
        data,
    });
}

pub fn add_disk_info(
    output: &mut Vec<Section>,
    warnings: &mut Vec<LoadWarning>,
    errors: &mut Vec<(String, String)>, //name, err
    verbose: bool,
    disks_input: Result<Vec<crate::getinfo::DiskInfo>, sysinfo::Error>,
) {
    if let Ok(disks) = disks_input {
        for (name, mount, total, available, used, percent) in disks {
            let mut data = Vec::new();
            if used.is_none() || percent.is_none() {
                errors.push((format!("disk: {mount}"), "Invalid disk capacity".into()));
            }
            if verbose {
                data.push(("mount_point".into(), mount.clone(), Status::Success));
                data.push((
                    "total_space_bytes".into(),
                    total.to_string(),
                    Status::Success,
                ));
            }
            data.push((
                "available_space_bytes".into(),
                available.to_string(),
                Status::Success,
            ));
            if verbose {
                data.push(match used {
                    Some(value) => (
                        "used_space_bytes".into(),
                        value.to_string(),
                        Status::Success,
                    ),
                    None => ("used_space_bytes".into(), ERR_OUTPUT.into(), Status::Error),
                });
            }
            data.push(match percent {
                Some(value) => (
                    "usage_percent".into(),
                    value.to_string(),
                    Metric::DiskPercent(mount).check(value, warnings),
                ),
                None => ("usage_percent".into(), ERR_OUTPUT.into(), Status::Error),
            });
            output.push(Section {
                label: format!("disk: {name} info"),
                data,
            });
        }
    } else if let Err(e) = disks_input {
        let name = String::from("disk info");
        let data = vec![("err".into(), ERR_OUTPUT.into(), Status::Error)];
        output.push(Section { label: name, data });
        errors.push(("disk info".to_string(), e.to_string()));
    }
}

pub fn add_process_info(
    output: &mut Vec<Section>,
    errors: &mut Vec<(String, String)>, //name, err
    verbose: bool,
    processes_input: &mut Result<Vec<(u32, String, u64)>, sysinfo::Error>,
) {
    if let Ok(processes) = processes_input {
        let mut data: Vec<(String, String, Status)>;
        let total_process_num = processes.len();
        processes.sort_by_key(|m| Reverse(m.2));
        if verbose {
            processes.truncate(30);
        } else {
            processes.truncate(10);
        }
        let displayed_process_num = processes.len();
        data = Vec::with_capacity(processes.len() + 1);
        for process in processes {
            let label = format!("{}(pid:{})_bytes", process.1, process.0);
            let mem = process.2.to_string();
            data.push((label, mem, Status::Success));
        }
        data.push((
            "number_of_cases_omitted_thereafter_cases".to_string(),
            (total_process_num - displayed_process_num).to_string(),
            Status::Success,
        ));
        output.push(Section {
            label: "process info".to_string(),
            data,
        });
    } else if let Err(e) = processes_input {
        let name = "process_info".to_string();
        let data = vec![("err".into(), ERR_OUTPUT.into(), Status::Error)];
        output.push(Section { label: name, data });
        errors.push(("process_info".to_string(), e.to_string()));
    }
}

pub fn add_network_info(
    output: &mut Vec<Section>,
    errors: &mut Vec<(String, String)>, //name, err
    verbose: bool,
    network_input: &mut Result<Vec<(String, u64, u64)>, sysinfo::Error>,
) {
    let _ = errors;
    if let Ok(network) = network_input {
        let mut data: Vec<(String, String, Status)>;
        let total_network_num = network.len();
        network.sort_by_key(|n| Reverse(n.1 + n.2));
        if verbose {
            network.truncate(30);
        } else {
            network.truncate(10);
        }
        let display_network_num = network.len();
        data = Vec::with_capacity(network.len() + 1);
        for nw in network {
            let interface = nw.0.to_owned();
            let data_size = nw.1 + nw.2;
            data.push((
                format!("{interface}_bytes"),
                data_size.to_string(),
                Status::Success,
            ));
        }
        data.push((
            "number_of_cases_omitted_thereafter_cases".to_string(),
            (total_network_num - display_network_num).to_string(),
            Status::Success,
        ));
        output.push(Section {
            label: "network_info".to_string(),
            data,
        });
    } else if let Err(e) = network_input {
        let name = "network_info".to_string();
        let data = vec![("err".into(), ERR_OUTPUT.into(), Status::Error)];
        output.push(Section { label: name, data });
        errors.push(("network_info".to_string(), e.to_string()));
    }
}

pub fn add_component_info(
    output: &mut Vec<Section>,
    warnings: &mut Vec<LoadWarning>,
    errors: &mut Vec<(String, String)>, //name, err
    verbose: bool,
    components: Result<Vec<(String, Option<f32>)>, sysinfo::Error>,
) {
    let mut data: Vec<(String, String, Status)>;
    match components {
        Ok(comp) => {
            data = Vec::new();
            let mut sum = 0.0;
            let mut count = 0;
            let mut summary_status = Status::Success;
            for (label, reading) in comp {
                match reading.filter(|v| v.is_finite()) {
                    Some(temp) => {
                        let status =
                            Metric::TemperatureCelsius(label.clone()).check(temp.into(), warnings);
                        if status == Status::Warning {
                            summary_status = Status::Warning;
                        }
                        sum += f64::from(temp);
                        count += 1;
                        if verbose {
                            data.push((format!("{label}_celsius"), temp.to_string(), status));
                        }
                    }
                    None => {
                        summary_status = Status::Warning;
                        errors.push((
                            format!("component_info: {label}"),
                            "couldn't get temperature.".into(),
                        ));
                        if verbose {
                            data.push((
                                format!("{label}_celsius"),
                                ERR_OUTPUT.into(),
                                Status::Error,
                            ));
                        }
                    }
                }
            }
            if count == 0 && data.is_empty() {
                let key = if verbose {
                    "temperature_celsius"
                } else {
                    "temperature_average_celsius"
                };
                data.push((key.into(), ERR_OUTPUT.into(), Status::Error));
                errors.push((
                    "component_info".into(),
                    "No temperature data available".into(),
                ));
            } else if !verbose {
                // A hot sensor must remain visible even when the average is low.
                let average = sum / f64::from(count);
                data.push((
                    "temperature_average_celsius".into(),
                    format!("{average:.2}"),
                    summary_status,
                ));
            }
            output.push(Section {
                label: "component_info".to_string(),
                data,
            });
        }
        Err(e) => {
            output.push(Section {
                label: "component_info".into(),
                data: vec![(
                    "temperature_celsius".into(),
                    ERR_OUTPUT.into(),
                    Status::Error,
                )],
            });
            errors.push(("component_info".to_string(), e.to_string()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_temperature_list_reports_error_in_both_modes() {
        for verbose in [false, true] {
            let (mut output, mut errors, mut warnings) = (vec![], vec![], vec![]);
            add_component_info(&mut output, &mut warnings, &mut errors, verbose, Ok(vec![]));
            assert!(warnings.is_empty());
            let row = &output[0].data[0];
            assert_eq!(row.1, "N/A");
            assert!(row.2 == Status::Error);
            assert!(!errors.is_empty());
        }
    }

    #[test]
    fn partial_temperature_uses_only_valid_readings() {
        let (mut output, mut errors, mut warnings) = (vec![], vec![], vec![]);
        let sensors = vec![
            ("a".into(), Some(30.0)),
            ("b".into(), None),
            ("c".into(), Some(40.0)),
        ];
        add_component_info(&mut output, &mut warnings, &mut errors, false, Ok(sensors));
        assert!(warnings.is_empty());
        let row = &output[0].data[0];
        assert_eq!(row.1, "35.00");
        assert!(row.2 == Status::Warning);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn invalid_disk_capacity_keeps_available_space() {
        let (mut output, mut errors, mut warnings) = (vec![], vec![], vec![]);
        let disks = vec![("test".into(), "/".into(), 10, 20, None, None)];
        add_disk_info(&mut output, &mut warnings, &mut errors, true, Ok(disks));
        assert!(warnings.is_empty());
        let rows = &output[0].data;
        assert!(rows[2].2 == Status::Success);
        for row in &rows[3..5] {
            assert_eq!(row.1, "N/A");
            assert!(row.2 == Status::Error);
        }
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn usage_checks_are_inclusive_and_preserve_raw_values() {
        let (mut output, mut warnings) = (vec![], vec![]);
        add_cpu_info(&mut output, &mut warnings, false, 84.9, 4);
        add_cpu_info(&mut output, &mut warnings, false, 85.0, 4);
        add_mem_info(
            &mut output,
            &mut warnings,
            false,
            100000,
            90123,
            Some(90.123),
        );
        assert!(output[0].data[0].2 == Status::Success);
        assert!(output[1].data[0].2 == Status::Warning);
        assert!(output[2].data[0].2 == Status::Warning);
        assert_eq!(warnings.len(), 2);
        assert_eq!(warnings[0].metric, Metric::CpuPercent);
        assert_eq!(
            warnings[1],
            LoadWarning {
                metric: Metric::MemoryPercent,
                value: 90.123,
                threshold: 85.0
            }
        );
    }

    #[test]
    fn hot_sensor_is_recorded_once_even_with_low_average() {
        for verbose in [false, true] {
            let (mut output, mut warnings) = (vec![], vec![]);
            let sensors = vec![("hot".into(), Some(80.0)), ("cold".into(), Some(30.0))];
            add_component_info(
                &mut output,
                &mut warnings,
                &mut vec![],
                verbose,
                Ok(sensors),
            );
            assert!(output[0].data[0].2 == Status::Warning);
            assert_eq!(warnings.len(), 1);
            assert_eq!(warnings[0].metric, Metric::TemperatureCelsius("hot".into()));
            assert_eq!(warnings[0].value, 80.0);
        }
    }

    #[test]
    fn disk_warning_identifies_mount() {
        let (mut output, mut warnings) = (vec![], vec![]);
        let disks = vec![("test".into(), "/data".into(), 100, 10, Some(90), Some(90.0))];
        add_disk_info(&mut output, &mut warnings, &mut vec![], true, Ok(disks));
        assert!(output[0].data[4].2 == Status::Warning);
        assert_eq!(warnings[0].metric, Metric::DiskPercent("/data".into()));
    }
}
