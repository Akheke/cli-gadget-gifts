use clap::Parser;

mod args;
mod data;
mod getinfo;
mod report;
fn main() -> Result<(), std::io::Error> {
    let stdout = std::io::stdout();
    let stderr = std::io::stderr();
    let args = args::Args::parse();

    let worning = report::report(args, stdout, stderr)?;
    Ok(())
}
