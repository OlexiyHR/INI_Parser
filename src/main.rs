use clap::{Parser, Subcommand};
use ini_parser_hromiak::parse_ini;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

/// INI Parser CLI
#[derive(Parser)]
#[command(
    name = "ini_parser",
    version,
    about = "Parse INI files into structured data.",
    author = "Oleksii Hromiak"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Parse an INI file and print its structure
    Parse {
        /// Path to the INI file
        file: PathBuf,
    },

    /// Show project credits
    Credits,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Parse { file } => {
            let content = match fs::read_to_string(&file) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Failed to read file {}: {}", file.display(), e);
                    exit(1);
                }
            };

            match parse_ini(&content) {
                Ok(parsed) => {
                    println!("Parsed INI structure:\n{:#?}", parsed);
                }
                Err(e) => {
                    eprintln!("Parsing error: {}", e);
                    exit(2);
                }
            }
        }
        Commands::Credits => {
            println!("INI Parser Project");
            println!("Author: Oleksii Hromiak, Group - 1I");
            println!(
                "Description: A parser that reads INI configuration files and structures their data."
            );
        }
    }
}
