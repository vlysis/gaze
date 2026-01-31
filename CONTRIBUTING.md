# Contributing

## Building

```sh
cargo build
```

## Running in development

```sh
cargo run -- [OPTIONS] [PATH]
```

## Project Structure

```
src/
  main.rs      CLI args and entry point
  scan.rs      Directory scanning (jwalk parallel walker)
  tree.rs      Tree data structure, size aggregation
  display.rs   Terminal rendering, bars, colors
```

## Adding Features

- **New CLI flags** - Add fields to the `Args` struct in `src/main.rs` (uses clap derive)
- **Scan behavior** - Modify `src/scan.rs` (jwalk walker configuration)
- **Display changes** - Modify `src/display.rs` (rendering, colors, bar format)
- **Tree logic** - Modify `src/tree.rs` (aggregation, sorting, filtering)

## Code Style

Format with `cargo fmt` and lint with `cargo clippy` before submitting changes.
