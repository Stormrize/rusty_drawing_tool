# Rusty Drawing Tool

A tiny, cross-platform drawing tool written in Rust. No GPU, no heavy framework — just a window, a pixel buffer, and good old CPU rendering.

<!-- Screenshot goes here -->
<!-- ![Rusty Drawing Tool in action](assets/screenshot.png) -->

---

## What is it?

It's a small MS Paint-style app that stays out of your way:

- **Tools** — pencil, eraser, line, rectangle, ellipse, and text
- **Colors** — a 12-color palette
- **Brush size** — adjust anything from 1 to 32 px with a slider
- **Undo** — up to 16 steps back
- **Files** — open and save PNG / JPEG through a native file dialog
- **Live preview** — see what you're about to draw before you release the mouse
- **Cross-platform** — runs wherever `winit` and `softbuffer` do (Linux, Windows, macOS)

The whole thing is deliberately lightweight: every pixel is drawn straight into a `softbuffer` surface, and the canvas itself is just a `Vec<u32>` of colors. Simple, fast, hackable.

## Tech stack

| Crate                                                                                       | What it does                         |
| ------------------------------------------------------------------------------------------- | ------------------------------------ |
| [`winit`](https://crates.io/crates/winit)                                                   | Window creation and input events     |
| [`softbuffer`](https://crates.io/crates/softbuffer)                                         | CPU rendering to the window          |
| [`image`](https://crates.io/crates/image)                                                   | Loading and saving PNG / JPEG        |
| [`rfd`](https://crates.io/crates/rfd)                                                       | Native open / save file dialogs      |
| [`font8x8`](https://crates.io/crates/font8x8)                                               | Bitmap font for the text tool and UI |
| [`log`](https://crates.io/crates/log) + [`env_logger`](https://crates.io/crates/env_logger) | Logging                              |

## Getting started

You'll need a recent Rust toolchain (edition 2024, so Rust 1.85+).

```sh
git clone <your-repo-url>
cd rusty_drawing_tool
cargo run --release
```

Or build a binary directly:

```sh
cargo build --release
```

## Controls

| Input             | Action                                     |
| ----------------- | ------------------------------------------ |
| Left mouse button | Draw / pick a tool, color, or button       |
| `Ctrl + Z`        | Undo                                       |
| `Ctrl + S`        | Save (asks for a path the first time)      |
| `Ctrl + O`        | Open an image                              |
| `Enter`           | Commit text (while typing)                 |
| `Escape`          | Cancel text (while typing)                 |
| `Backspace`       | Delete the last character in the text tool |

## Notes

- The canvas resizes with the window; the drawing is kept and the new area is filled with white.
- Opened images are scaled to fit the canvas while keeping their aspect ratio.
- Saved files are RGB, so transparent imagery is flattened onto white.

## Status

Early days and happily hackable. If something looks rough, it probably is — PRs and ideas are welcome.
