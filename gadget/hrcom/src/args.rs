use clap::{Parser, ValueEnum};

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum, Hash, Debug)]
pub enum TargetItem {
    Os,
    #[value(alias = "mem")]
    Memory,
    Cpu,
    Disk,
    #[value(alias = "proc")]
    Process,
    #[value(alias = "net")]
    Network,
    #[value(alias = "temp", alias = "component", alias = "comp")]
    Temperature,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum, Debug)]
pub enum OutputFormat {
    Table,
    Json,
    Plain,
}

#[derive(Parser, Debug)]
#[command(author, version, about)]
pub struct Args {
    #[arg(value_enum, long, short, value_delimiter = ',')]
    pub show: Vec<TargetItem>,
    #[arg(short, long, value_enum)]
    pub format: Option<OutputFormat>,
    #[arg(short, long)]
    pub verbose: bool,
}
