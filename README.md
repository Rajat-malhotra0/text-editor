# Text Editor

A simple, efficient, cross-platform terminal text editor written in Rust.

## Features

- Cross-platform support (Windows, macOS, Linux) via crossterm
- File opening and creation
- Save files to disk
- Horizontal and vertical scrolling
- Status bar with filename, modification status, and line position
- Message bar for notifications
- Unsaved changes warning before quitting

## Installation

Make sure you have Rust installed, then build the project:

```bash
cargo build --release
```

The binary will be available at `target/release/text-editor`.

## Usage

Open the editor without a file:

```bash
cargo run
```

Open a specific file:

```bash
cargo run -- filename.txt
```

If the file does not exist, it will be created when you save.

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| Ctrl-S | Save file |
| Ctrl-Q | Quit (warns if unsaved changes) |
| Arrow Keys | Move cursor |
| Home | Jump to beginning of line |
| End | Jump to end of line |
| PageUp | Move up one screen |
| PageDown | Move down one screen |
| Backspace | Delete character before cursor |
| Delete | Delete character at cursor |
| Enter | Insert new line |

## Dependencies

- crossterm - Terminal manipulation
- anyhow - Error handling

## License

MIT