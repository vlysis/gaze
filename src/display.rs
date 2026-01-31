use colored::*;
use terminal_size::{terminal_size, Width};

use crate::tree::DirEntry;

struct Layout {
    /// Width of the bar section (between │ markers)
    bar_width: usize,
    /// Width available for the name + padding between connector and bar
    name_width: usize,
}

pub fn render_tree(root: &DirEntry, max_depth: usize, max_entries: usize, min_pct: u32) {
    let term_width = terminal_size()
        .map(|(Width(w), _)| w as usize)
        .unwrap_or(80);

    // Layout: "  SIZE  INDENT CONN NAME...PAD  │BAR│ PCT%"
    // Fixed parts: size(9) + gap(1) + bar_borders(2) + gap(1) + pct(4) = 17
    let fixed = 17;
    let available = term_width.saturating_sub(fixed);
    let bar_width = (available * 35 / 100).max(10).min(40);
    let name_width = available.saturating_sub(bar_width);

    let layout = Layout {
        bar_width,
        name_width,
    };

    let root_size = root.size;

    // Collect all lines, then print
    let mut lines: Vec<String> = Vec::new();
    render_children(
        root,
        max_depth,
        max_entries,
        min_pct,
        0,
        root_size,
        &layout,
        &mut lines,
    );

    // Print children (largest at top, like dust)
    for line in &lines {
        println!("{}", line);
    }

    // Root line at bottom
    let size_str = format_size(root.size);
    let root_label = root.path.to_string_lossy();
    let bar = make_bar(root_size, root_size, layout.bar_width);
    let pct = "100%";
    let name_space = layout.name_width.saturating_sub(root_label.len() + 2);
    let pad: String = " ".repeat(name_space);
    println!(
        "{:>9} {}{}  {} {}",
        size_str.bold().white(),
        root_label.bold().white(),
        pad,
        bar,
        pct.bold().white(),
    );
}

fn render_children(
    entry: &DirEntry,
    max_depth: usize,
    max_entries: usize,
    min_pct: u32,
    depth: usize,
    root_size: u64,
    layout: &Layout,
    lines: &mut Vec<String>,
) {
    if depth >= max_depth || entry.children.is_empty() {
        return;
    }

    let parent_size = entry.size;

    // Filter children that meet the minimum percentage threshold
    let visible: Vec<&DirEntry> = entry
        .children
        .iter()
        .filter(|c| {
            if parent_size == 0 {
                return true;
            }
            let pct = (c.size as f64 / parent_size as f64 * 100.0) as u32;
            pct >= min_pct
        })
        .collect();

    let display_count = visible.len().min(max_entries);
    let remaining = visible.len().saturating_sub(max_entries);
    let filtered = entry.children.len() - visible.len();

    for (i, child) in visible.iter().take(display_count).enumerate() {
        let is_first = i == 0;
        let is_last = i == display_count - 1 && remaining == 0 && filtered == 0;

        let connector = if is_first && is_last {
            "───"
        } else if is_first {
            "┌──"
        } else if is_last {
            "└──"
        } else {
            "├──"
        };

        let indent = "  ".repeat(depth);
        let pct_of_parent = if parent_size > 0 {
            (child.size as f64 / parent_size as f64 * 100.0) as u32
        } else {
            0
        };

        let size_str = format_size(child.size);
        let bar = make_bar(child.size, root_size, layout.bar_width);
        let pct_str = format!("{:>3}%", pct_of_parent);

        // Build the name section: "  ┌── name·····"
        let prefix = format!("{}{} ", indent, connector);
        let prefix_display_len = indent.len() + 4; // connector is 3 chars + space
        let name = &child.name;
        let used = prefix_display_len + name.len();
        let pad_len = layout.name_width.saturating_sub(used);
        let dots = if pad_len > 2 {
            format!(" {}", "·".repeat(pad_len - 1).dimmed())
        } else {
            " ".repeat(pad_len)
        };

        let colored_name = color_by_pct(name, pct_of_parent);
        let colored_pct = color_by_pct(&pct_str, pct_of_parent);

        lines.push(format!(
            "{:>9} {}{}{} {} {}",
            size_str, prefix, colored_name, dots, bar, colored_pct,
        ));

        // Recurse
        render_children(child, max_depth, max_entries, min_pct, depth + 1, root_size, layout, lines);
    }

    let hidden = remaining + filtered;
    if hidden > 0 {
        let indent = "  ".repeat(depth);
        let msg = if filtered > 0 && remaining > 0 {
            format!("[{} below {}%, {} more]", filtered, min_pct, remaining)
        } else if filtered > 0 {
            format!("[{} below {}%]", filtered, min_pct)
        } else {
            format!("[{} more]", remaining)
        };
        let prefix = format!("{}└── ", indent);
        let prefix_display_len = indent.len() + 4;
        let used = prefix_display_len + msg.len();
        let pad_len = layout.name_width.saturating_sub(used);
        let pad = " ".repeat(pad_len);
        let empty_bar = format!(
            "│{}│",
            " ".repeat(layout.bar_width)
        );
        lines.push(format!(
            "          {}{}{}  {} {}",
            prefix,
            msg.dimmed(),
            pad,
            empty_bar.dimmed(),
            "    ",
        ));
    }
}

fn make_bar(size: u64, root_size: u64, width: usize) -> String {
    let fraction = if root_size > 0 {
        size as f64 / root_size as f64
    } else {
        0.0
    };
    let pct = (fraction * 100.0) as u32;
    let filled = ((fraction * width as f64) as usize).min(width);
    let empty = width.saturating_sub(filled);

    let filled_str: String = "█".repeat(filled);
    let empty_str: String = " ".repeat(empty);

    let colored_filled = color_by_pct(&filled_str, pct);
    format!("│{}{}│", colored_filled, empty_str)
}

fn color_by_pct(text: &str, percentage: u32) -> ColoredString {
    match percentage {
        0..=24 => text.green(),
        25..=49 => text.yellow(),
        50..=74 => text.magenta(),
        _ => text.red(),
    }
}

fn format_size(bytes: u64) -> String {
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
