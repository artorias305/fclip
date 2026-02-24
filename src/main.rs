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
    let args: Vec<String> = args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <file_or_dir> ...", args[0]);
        std::process::exit(1);
    }

    let mut clipboard = Clipboard::new()?;

    let mut recursive = false;
    let mut files: Vec<String> = Vec::new();
    for arg in &args[1..] {
        match arg.as_str() {
            "-r" | "--recursive" => recursive = true,
            "-c" | "--clean" => {
                clipboard.clear()?;
                return Ok(());
            }
            other => files.push(other.to_string()),
        }
    }

    if files.is_empty() {
        eprintln!("No files or directories provided.");
        std::process::exit(1);
    }

    let mut total: String = String::new();

    for file in files {
        let file_path = Path::new(&file);
        if !file_path.exists() {
            eprintln!("Error: path does not exist: {}", file_path.display());
            continue;
        }
        process_path(file_path, recursive, &mut total)?;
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
