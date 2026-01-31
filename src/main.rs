mod display;
mod scan;
mod tree;

use std::path::PathBuf;

use clap::{Parser, ValueEnum};

/// A fast, colorful disk space analyzer
#[derive(Parser)]
#[command(name = "gaze", version, about)]
struct Args {
    /// Directory to analyze
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Max depth to display
    #[arg(short, long, default_value_t = 3)]
    depth: usize,

    /// Number of entries per level
    #[arg(short, long, default_value_t = 10)]
    num: usize,

    /// Show hidden files/directories
    #[arg(short, long)]
    all: bool,

    /// Minimum percentage of parent to display (0 to show everything)
    #[arg(long, default_value_t = 1)]
    min_pct: u32,

    /// Sort order for entries
    #[arg(short, long, value_enum, default_value_t = SortOrder::Name)]
    sort: SortOrder,
}

#[derive(Clone, ValueEnum)]
enum SortOrder {
    Size,
    Name,
}

fn main() {
    let args = Args::parse();

    let path = match args.path.canonicalize() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error: cannot access '{}': {}", args.path.display(), e);
            std::process::exit(1);
        }
    };

    if !path.is_dir() {
        eprintln!("Error: '{}' is not a directory", path.display());
        std::process::exit(1);
    }

    let mut root = scan::scan_directory(&path, args.all);
    match args.sort {
        SortOrder::Size => root.sort_children_by_size(),
        SortOrder::Name => root.sort_children_by_name(),
    }
    display::render_tree(&root, args.depth, args.num, args.min_pct);
}
