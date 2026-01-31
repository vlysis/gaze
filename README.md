# space_rs

A fast, colorful disk space analyzer for the terminal. Inspired by tools like [dust](https://github.com/bootandy/dust).

Scans directories using parallel filesystem traversal and displays results as a sorted tree with inline bar charts.

## Example Output

```
 657.8 MB ┌── node_modules   ██████████████████████░░  98%
  11.2 MB ├── images          ░░░░░░░░░░░░░░░░░░░░░░░░   1%
 148.1 KB └── src             ░░░░░░░░░░░░░░░░░░░░░░░░   0%
 669.1 MB   /Users/vivek/project
```

- Sizes are human-readable (B, KB, MB, GB, TB)
- Bars are color-coded by percentage: green (<25%), yellow (25-50%), magenta (50-75%), red (>75%)
- Entries sorted largest-first with tree connectors

## Installation

Requires [Rust](https://rustup.rs/) 1.70+.

```sh
cargo build --release
```

The binary will be at `target/release/space_rs`.

To install it to your PATH:

```sh
cargo install --path .
```

## Usage

```
space_rs [OPTIONS] [PATH]
```

### Arguments

| Argument | Description | Default |
|----------|-------------|---------|
| `PATH` | Directory to analyze | `.` (current directory) |

### Options

| Flag | Description | Default |
|------|-------------|---------|
| `-d, --depth <N>` | Max depth to display | `3` |
| `-n, --num <N>` | Number of entries per level | `10` |
| `-a, --all` | Show hidden files/directories | off |
| `-h, --help` | Print help | |
| `-V, --version` | Print version | |

### Examples

Analyze the current directory:

```sh
space_rs
```

Analyze a specific path with limited depth:

```sh
space_rs /home/user/projects -d 2
```

Show only the top 5 entries per level, including hidden dirs:

```sh
space_rs -n 5 -a
```

## Architecture

| File | Purpose |
|------|---------|
| `src/main.rs` | CLI entry point and argument parsing (clap) |
| `src/scan.rs` | Parallel directory scanning with jwalk |
| `src/tree.rs` | Tree data structure and bottom-up size aggregation |
| `src/display.rs` | Colored tree rendering with bar charts |

### Dependencies

- **clap** v4 - CLI argument parsing with derive macros
- **jwalk** - Parallel filesystem traversal
- **colored** - Terminal color output
- **terminal_size** - Terminal width detection

## License

MIT
