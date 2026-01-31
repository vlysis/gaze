use std::collections::HashMap;
use std::path::{Path, PathBuf};

use indicatif::{ProgressBar, ProgressStyle};
use jwalk::WalkDir;

use crate::tree::{self, DirEntry};

pub fn scan_directory(path: &Path, show_hidden: bool) -> DirEntry {
    let mut sizes: HashMap<PathBuf, u64> = HashMap::new();

    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.cyan} {msg}")
            .unwrap()
            .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"),
    );

    let walker = WalkDir::new(path)
        .sort(true)
        .skip_hidden(!show_hidden);

    let mut file_count: u64 = 0;
    let mut total_size: u64 = 0;

    for entry in walker {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };

        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };

        if metadata.is_file() {
            let file_size = metadata.len();
            let file_path = entry.path();
            total_size += file_size;
            file_count += 1;

            if file_count % 500 == 0 {
                pb.set_message(format!(
                    "{} files scanned ({})",
                    file_count,
                    format_size_short(total_size),
                ));
                pb.tick();
            }

            if let Some(parent) = file_path.parent() {
                *sizes.entry(parent.to_path_buf()).or_insert(0) += file_size;
            }
        }
    }

    pb.finish_and_clear();

    tree::build_tree(path, sizes)
}

fn format_size_short(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;
    const TB: u64 = 1024 * GB;

    if bytes >= TB {
        format!("{:.1} TB", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}
