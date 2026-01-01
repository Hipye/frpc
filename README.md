# Cross-Platform Image Editor

A cross-platform image editor built with Rust and Slint.

## Features

- Open, edit, and save images
- Apply various filters (Grayscale, Sepia, Invert, Blur, Sharpen)
- Adjust brightness and contrast
- Basic image editing tools
- Cross-platform support (Windows, macOS, Linux)

## Architecture

- **UI Layer**: Slint for cross-platform UI
- **Image Processing**: Rust with the `image` crate
- **File Dialogs**: `rfd` crate for cross-platform file dialogs
- **Build System**: Slint build integration with Cargo

## Building

```bash
cargo build
```

## Running

```bash
cargo run
```

## Structure

- `ui/image_editor.slint`: Slint UI definition
- `src/main.rs`: Rust application logic
- `build.rs`: Slint build configuration

## Dependencies

- `slint`: For the UI framework
- `image`: For image processing
- `rfd`: For file dialogs
- `env_logger`: For logging

## Development

The application uses a Model-View-Controller pattern where:
- The Slint UI provides the view layer
- The Rust code provides the controller and model layers
- Image processing is handled by the Rust backend