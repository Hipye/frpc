# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a cross-platform image editor built with Rust and the Iced GUI framework. It provides local mosaic editing and arrow annotation tools for images.

## Build and Run Commands

```bash
# Build the application
cargo xwin build --target x86_64-pc-windows-msvc

# Build in release mode (optimized)
cargo xwin build --release --target x86_64-pc-windows-msvc

# Run the application
cargo xwin run

# Run in release mode
cargo xwin run --release

# Check for compilation errors
cargo check

# Run tests (if any exist)
cargo xwin test
```

**Note**: This project uses `cargo xwin` for cross-compilation to Windows from Linux. For native builds, use standard `cargo` commands.

## Architecture

### Core Components

1. **`src/main.rs`** - Main application entry point
   - Implements Iced `Application` trait
   - Defines UI layout and widgets
   - Handles view rendering with three-panel layout (toolbar, left panel, image area, status bar)

2. **`src/state.rs`** - Application state management
   - `ImageEditorState` struct manages all application state
   - `Message` enum defines all user interactions
   - Handles coordinate transformation (screen → image coordinates)
   - Manages mouse event tracking for drawing operations

3. **`src/image_processor.rs`** - Core image processing logic
   - `ImageProcessor` struct with optimized mosaic and arrow algorithms
   - Multi-threaded processing using Rayon for large images
   - Anti-aliased arrow drawing with subpixel precision
   - Display scaling for large images (max 2048px)

### Key Design Patterns

- **Model-View-Controller**: Iced framework pattern with state, messages, and update/view functions
- **Message-Driven**: All UI interactions produce `Message` enums processed by `update()`
- **Clone-on-Write**: ImageProcessor maintains original buffer for reset functionality
- **Async Operations**: File I/O uses async commands with `tokio` and `rfd`

### Data Flow

```
User Action → Message → State.update() → ImageProcessor → UI Update
```

## Key Features Implementation

### Local Mosaic Tool
- Adjustable brush radius (5-50px) and intensity (0.1-1.0)
- Path-based drawing: collects mouse points and applies mosaic along path
- Optimized algorithm:
  - Calculates affected region bounding box
  - Creates mosaic cache with average colors per block
  - Multi-threaded processing for images > 1M pixels
  - Distance-based blending for smooth transitions

### Arrow Annotation
- Coordinate-based drawing (start/end points)
- Adjustable width (1-20px)
- Anti-aliased rendering:
  - Thick lines using triangle fill with super-sampling
  - Arrow heads with proper geometry
  - Real-time preview during drawing

### Image Scaling
- Large images (>2048px) are scaled for display
- Original resolution preserved for editing
- Display scale factor tracked for coordinate transformation

## Important Code Locations

### Mosaic Algorithm (image_processor.rs:188-221)
```rust
pub fn apply_brush_mosaic(&mut self, path: &[(u32, u32)], radius: u32, intensity: f32)
```
- Core mosaic application with caching and optimization

### Arrow Drawing (image_processor.rs:510-537)
```rust
fn draw_arrow_to_image_internal(&mut self, start: (u32, u32), end: (u32, u32))
```
- Anti-aliased line and arrow head rendering

### Coordinate Transformation (state.rs:567-586)
```rust
fn screen_to_image_coords(&self, screen_x: f32, screen_y: f32) -> Option<(u32, u32)>
```
- Converts mouse coordinates to image pixel coordinates
- Accounts for display scaling and cursor offset

### State Update (state.rs:105-521)
```rust
pub fn update(&mut self, message: Message) -> iced::Command<Message>
```
- Central message handler
- Manages mode toggles, file I/O, drawing operations

## Development Notes

### Chinese Localization
- All UI text and status messages are in Chinese
- Font selection per OS: Microsoft YaHei (Windows), WenQuanYi Micro Hei (Linux), PingFang SC (macOS)

### Performance Optimizations
- Multi-threading threshold: 1,000,000 pixels
- Mosaic cache avoids redundant color calculations
- Display scaling prevents UI lag with large images
- Batch pixel operations in blocks rather than per-pixel

### Mouse Event Handling
- `MouseMoved` updates `last_mouse_event` with timestamp
- `MousePressed` initiates drawing mode
- `MouseReleased` finalizes operations
- `OnMouseHold` provides continuous drawing at ~30fps

### Common Issues
- **Coordinate mismatch**: Ensure `cursor_offset` is properly calibrated
- **Display scaling**: Always use `display_scale()` when converting coordinates
- **Borrow checker**: Use `Arc<Mutex<>>` for parallel image buffer access

## Testing Strategy

The codebase includes test infrastructure in `image_processor.rs` (lines 944-957):
- `image_buffer()` getter for pixel verification
- `arrows()` getter for arrow list inspection

Add tests to verify:
- Mosaic block size calculation
- Arrow geometry and anti-aliasing
- Coordinate transformations
- File I/O operations

## Configuration

### Cargo.toml Dependencies
- `iced`: GUI framework (v0.12, features: image, tokio, multi-window, canvas)
- `image`: Image processing (v0.25.9, PNG/JPEG only)
- `rfd`: File dialogs (v0.16.0)
- `rayon`: Parallel processing (v1.10)
- `tokio`: Async runtime (v1, full features)

### Release Profile
- `opt-level = 'z'`: Optimize for size
- `lto = true`: Link-time optimization
- `panic = 'abort'`: No unwinding code

## Git History Context

Recent commits focus on:
- Arrow width control (798868e)
- Mosaic algorithm optimization and anti-aliased arrows (6131cd6)
- Drawing quality improvements (c9ac1c9)
- Local mosaic and arrow tools (9c4beb1)
- UI refactoring (829fc66)

## Future Development Considerations

When modifying this codebase:
1. **Coordinate system**: Be consistent with screen-to-image coordinate conversion
2. **Thread safety**: Use Rayon for parallel operations, protect shared state properly
3. **Display scaling**: Update display buffer when image changes
4. **Mode management**: Toggle modes exclusively (mosaic vs arrow)
5. **Error handling**: Use `ImageProcessorError` for image operations
6. **Logging**: Use `log` crate for debugging coordinate transformations and performance