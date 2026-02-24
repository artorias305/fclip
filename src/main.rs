use std::{
    env::args,
    error::Error,
    fs::{read_dir, read_to_string},
    path::{Path, PathBuf},
};

use arboard::Clipboard;
use clap::{Parser, ValueEnum};

#[derive(Parser)]
#[command(name = "fclip")]
#[command(about = "Copy file contents to clipboard", long_about = None)]
struct Cli {
    #[arg(value_name = "FILE_OR_DIR")]
    files: Vec<PathBuf>,

    #[arg(short, long)]
    recursive: bool,

    #[arg(short, long)]
    clean: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let mut clipboard = Clipboard::new()?;

    if cli.clean {
        clipboard.clear()?;
        return Ok(());
    }

    if cli.files.is_empty() {
        eprintln!("No files or directories provided.");
        std::process::exit(1);
    }

    let mut total = String::new();

    for file in cli.files {
        if !file.exists() {
            eprintln!("Error: path does not exist: {}", file.display());
            continue;
        }
        process_path(&file, cli.recursive, &mut total)?;
    }

    clipboard.set_text(total)?;
    Ok(())
}

fn process_path(path: &Path, recursive: bool, total: &mut String) -> Result<(), Box<dyn Error>> {
    if path.is_file() {
        match read_to_string(path) {
            Ok(content) => total.push_str(&content),
            Err(e) => eprintln!("Failed to read file {}: {}", path.display(), e),
        }
    } else if path.is_dir() {
        process_dir(path, recursive, total)?;
    }
    Ok(())
}

fn process_dir(dir: &Path, recursive: bool, total: &mut String) -> Result<(), Box<dyn Error>> {
    for entry_result in read_dir(dir)? {
        match entry_result {
            Ok(entry) => {
                let entry_path = entry.path();
                if entry_path.is_file() {
                    match read_to_string(&entry_path) {
                        Ok(content) => total.push_str(&content),
                        Err(e) => {
                            eprintln!("Failed to read file {}: {}", entry_path.display(), e)
                        }
                    }
                } else if entry_path.is_dir() && recursive {
                    process_dir(dir, recursive, total)?;
                }
            }
            Err(e) => {
                eprintln!("Failed to read directory entry in {}: {}", dir.display(), e);
                continue;
            }
        }
    }
    Ok(())
}
