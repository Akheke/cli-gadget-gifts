use crate::args;
use crate::data;
use crate::getinfo;
use std::io::{BufWriter, Write};
use std::{collections::HashSet, io::IsTerminal};

use tabled::{
    builder::Builder,
    settings::{Color, Style, object::Cell, panel::Panel},
};

fn status_to_string(status: data::Status) -> String {
    match status {
        data::Status::Success => "success",
        data::Status::Warning => "warning",
        data::Status::Error => "error",
    }
    .into()
}

pub fn report(
    args: args::Args,
    stdout: std::io::Stdout,
    stderr: std::io::Stderr,
) -> std::io::Result<Vec<data::LoadWarning>> {
    let selected_format = args.format.unwrap_or_else(|| {
        if stdout.is_terminal() {
            args::OutputFormat::Table
        } else {
            args::OutputFormat::Json
        }
    });
    let verbose = args.verbose;

    let show_set: HashSet<args::TargetItem> = args.show.into_iter().collect();

    let show = |item| show_set.is_empty() || show_set.contains(&item);
    let mut output: Vec<data::Section> = vec![];
    let mut load_warnings = Vec::new();
    let mut errors: Vec<(String, String)> = vec![];

    if show(args::TargetItem::Os) {
        let (os_name, kernel_version, host_name, uptime) = getinfo::get_os_info();
        data::add_os_info(
            &mut output,
            &mut errors,
            verbose,
            os_name,
            kernel_version,
            host_name,
            uptime,
        );
    }
    let sys = std::cell::LazyCell::new(|| getinfo::start(show(args::TargetItem::Cpu)));
    let system = || {
        sys.as_ref()
            .map_err(|e| std::io::Error::other(e.to_string()))
    };
    if show(args::TargetItem::Memory) {
        let (total_memory, used_memory, memory_usage_per) = getinfo::get_mem_info(system()?);
        data::add_mem_info(
            &mut output,
            &mut load_warnings,
            verbose,
            total_memory,
            used_memory,
            memory_usage_per,
        );
    }
    if show(args::TargetItem::Cpu) {
        let (cpu_usage, cpu_count) = getinfo::get_cpu_info(system()?);
        data::add_cpu_info(
            &mut output,
            &mut load_warnings,
            verbose,
            cpu_usage,
            cpu_count,
        );
    }
    if show(args::TargetItem::Disk) {
        let disks = getinfo::get_disk_info();
        data::add_disk_info(&mut output, &mut load_warnings, &mut errors, verbose, disks);
    }
    if show(args::TargetItem::Process) {
        let mut processes = getinfo::get_process_info(system()?);
        data::add_process_info(&mut output, &mut errors, verbose, &mut processes);
    }
    if show(args::TargetItem::Network) {
        let mut networks = getinfo::get_network_info();
        data::add_network_info(&mut output, &mut errors, verbose, &mut networks);
    }
    if show(args::TargetItem::Temperature) {
        let temp = getinfo::get_component_info();
        data::add_component_info(&mut output, &mut load_warnings, &mut errors, verbose, temp);
    }

    let mut out = BufWriter::new(stdout.lock());
    let mut eout = BufWriter::new(stderr.lock());
    match selected_format {
        args::OutputFormat::Table => {
            for section in output {
                let mut builder = Builder::default();
                if section.data.is_empty() {
                    builder.push_record(["data", "N/A", "warning"]);
                }
                let mut cell_colors: Vec<(usize, Color)> = Vec::new();
                for (idx, row) in section.data.into_iter().enumerate() {
                    match row.2 {
                        data::Status::Success => (),
                        data::Status::Warning => cell_colors.push((idx, Color::FG_YELLOW)),
                        data::Status::Error => cell_colors.push((idx, Color::FG_RED)),
                    }
                    builder.push_record([row.0, row.1, status_to_string(row.2)]);
                }

                let mut table = builder.build();
                table
                    .with(Style::rounded())
                    .with(Panel::header(section.label));

                for (idx, color) in cell_colors {
                    table.modify(Cell::new(idx + 1, 2), color);
                }
                let output = table.to_string();

                writeln!(out, "{}", output)?;
            }

            if !errors.is_empty() {
                let mut builder = Builder::default();
                for err in errors {
                    builder.push_record([err.0, err.1]);
                }
                let mut table = builder.build();
                table
                    .with(Style::rounded())
                    .with(Panel::header("errors info"));
                let output = table.to_string();

                writeln!(eout, "{}", output)?;
            }
        }
        args::OutputFormat::Json => {
            serde_json::to_writer_pretty(&mut out, &output)?;
            writeln!(out)?;
            if !errors.is_empty() {
                serde_json::to_writer_pretty(&mut eout, &errors)?;
                writeln!(eout)?;
            }
        }
        args::OutputFormat::Plain => {
            for section in output {
                writeln!(out, "{}", section.label)?;
                for data in section.data {
                    let status: String = status_to_string(data.2);
                    writeln!(out, "{}: {}   {}", data.0, data.1, status)?;
                }
            }

            for err in errors {
                writeln!(eout, "{}: {}", err.0, err.1)?;
            }
        }
    }
    out.flush()?;
    eout.flush()?;
    Ok(load_warnings)
}
