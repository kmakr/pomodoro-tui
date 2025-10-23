# Pomodoro TUI

A beautiful terminal-based Pomodoro timer built with Rust.

## Features

- Clean and intuitive Terminal User Interface (TUI)
- Customizable timer duration (default: 25 minutes)
- Visual progress bar showing elapsed time
- Color-coded timer states (Idle, Running, Paused, Completed)
- Keyboard controls for easy operation
- Real-time countdown display in MM:SS format

## Installation

Make sure you have Rust installed. Then build the project:

```bash
cargo build --release
```

## Usage

Run with default 25-minute timer:
```bash
cargo run --release
```

Run with custom duration (in minutes):
```bash
cargo run --release -- 45
```

## Controls

- **Space**: Start/Pause the timer
- **R**: Reset the timer to initial duration
- **Q**: Quit the application

## Timer States

- **Idle** (White): Timer is ready to start
- **Running** (Green): Timer is actively counting down
- **Paused** (Yellow): Timer is paused
- **Completed** (Red): Timer has finished

## Dependencies

- `ratatui` 0.28 - Terminal UI framework
- `crossterm` 0.28 - Terminal manipulation library

## How It Works

The Pomodoro technique is a time management method that uses a timer to break work into intervals, traditionally 25 minutes in length, separated by short breaks. This TUI application provides a simple, distraction-free way to track your Pomodoro sessions directly in your terminal.
