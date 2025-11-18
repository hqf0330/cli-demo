use std::path::Path;

use clap::{command, Parser};

#[derive(Debug, Parser)]
#[command(name = "rcli", version, author, about, long_about = None)]
pub struct Opts {
    #[command(subcommand)]
    pub cmd: Subcommand,
}

#[derive(Debug, Parser)]
pub enum Subcommand {
    #[command(name = "csv", about = "Show CSV, or convert CSV to other formats")]
    Csv(CsvOpt),
}

#[derive(Debug, Parser)]
pub struct CsvOpt {
    #[arg(short, long, value_name = "Input file path", value_parser = verify_input_file)]
    pub input: String,

    #[arg(
        short,
        long,
        value_name = "Onput file path",
        default_value = "output.json"
    )]
    pub output: String,

    #[arg(short, long, value_name = "Delimiter", default_value_t = ',')]
    pub delimiter: char,

    #[arg(long, default_value_t = true)]
    pub header: bool,
}

fn verify_input_file(file_name: &str) -> Result<String, &'static str> {
    if Path::new(file_name).exists() {
        Ok(file_name.into())
    } else {
        Err("File does not exist")
    }
}
