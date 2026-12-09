use clap::Parser;
use std::path::{Path, PathBuf};

#[derive(Parser)]
struct Cli {
    #[arg(default_value = "./")]
    path: PathBuf,

    #[arg(
        short = 'n',
        long,
        help = "Find <Name> file/directory",
        default_value = "",
        help_heading = Some("OPTIONS")
    )]
    name: String,

    #[arg(
        short = 'i',
        long,
        help = "Search into directories (recursive)",
        help_heading = Some("OPTIONS")
    )]
    into: bool,
}

fn walk(dir: &Path, needle: &str, into: bool) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_dir = entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false);
        let full = entry.path();

        if name.to_lowercase().contains(needle) {
            println!(
                "{:<20} {:<10} {}",
                name,
                if is_dir { "*" } else { " " },
                full.display()
            );
        }

        if into && is_dir {
            walk(&full, needle, into);
        }
    }
}

fn main() {
    let args = Cli::parse();
    let needle = args.name.to_lowercase();

    println!("{:<20} {:<10} {}", "Name", "Is Dir", "Path");
    walk(&args.path, &needle, args.into);
}
