# LEZAT OS

A lightweight, ASCII-driven operating system with a modular assistant, built in pure Rust on top of a minimal Linux foundation.

Designed for developers, power users, and low-spec hardware—delivering a fast, distraction-free, keyboard-driven environment without heavy desktop bloat.

## Core Goals
- **Ultra-Lightweight:** Runs smoothly on minimal hardware with low memory and CPU footprint.
- **Living ASCII Interface:** Crisp, animated text-based UI rendered natively without Electron or heavy compositors.
- **Modular Assistant:** Local-first command execution with optional, pluggable AI and voice modules.
- **Open & Transparent:** Built step by step in pure Rust for readability, memory safety, and community collaboration.

## Workspace Architecture
- `core-sys` — Low-level system access (memory, CPU, processes, and hardware telemetry).
- `ascii-render` — 2D character buffer and real-time ASCII animation engine.
- `jarvis-brain` — Local command parser, automation router, and optional AI plugins.
- `desktop-shell` — Main user workspace uniting system telemetry, renderer, and assistant.
- `os-image` — Minimal Linux build configuration, init scripts, and QEMU runner.

## Status
Early development (Work in Progress).

## Getting Started
```bash
# Check the entire workspace
cargo check

# Run the desktop shell prototype
cargo run -p desktop-shell