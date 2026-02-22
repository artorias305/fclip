use std::{
    env::args,
    error::Error,
    fs::{read_dir, read_to_string},
    path::Path,
};

use arboard::Clipboard;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <file_or_dir> ...", args[0]);
        std::process::exit(1);
    }

    let files = &args[1..];

    let mut clipboard = Clipboard::new()?;
    let mut total: String = String::new();

    for file in files {
        let file_path = Path::new(file);
        if !file_path.exists() {
            eprintln!("Error reading {}", file);
            continue;
        }
        if file_path.is_file() {
            let content = read_to_string(file_path)
                .map_err(|e| format!("Failed to read file {}: {}", file_path.display(), e))?;
            total.push_str(&content);
        } else if file_path.is_dir() {
            for entry_result in read_dir(file_path)? {
                let entry = match entry_result {
                    Ok(e) => e,
                    Err(e) => {
                        eprintln!(
                            "Failed to read directory entry in {}: {}",
                            file_path.display(),
                            e
                        );
                        continue;
                    }
                };
                let entry_path = entry.path();
                if entry_path.is_file() {
                    match read_to_string(&entry_path) {
                        Ok(content) => total.push_str(&content),
                        Err(e) => eprintln!("Failed to read file {}: {}", entry_path.display(), e),
                    }
                }
            }
        }
    }

    clipboard.set_text(total)?;
    Ok(())
}
