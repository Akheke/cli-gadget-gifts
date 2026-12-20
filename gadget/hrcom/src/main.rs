use std::io::{IsTerminal, Write};

use clap::Parser;

mod args;
mod charactor;
mod data;
mod getinfo;
mod report;
fn main() -> Result<(), std::io::Error> {
    let stdout = std::io::stdout();
    let stderr = std::io::stderr();
    let args = args::Args::parse();

    let show_ghost = match args.format {
        Some(args::OutputFormat::Table) => true,
        Some(_) => false,
        None => stdout.is_terminal(),
    };
    let warnings = report::report(args, stdout, stderr)?;
    if show_ghost {
        writeln!(
            std::io::stdout().lock(),
            "{}",
            charactor::render_ghost(&warnings)
        )?;
    }
    Ok(())
}
