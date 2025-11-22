# template-rust-hello-world
Template Example Rust Hello World

A simple Rust "Hello World" template that displays a greeting message with the current timestamp.

## Features

- Displays "Hello World" with a colored output
- Shows the current timestamp
- Uses two popular Cargo packages:
  - `chrono` - For date and time functionality
  - `colored` - For colored terminal output
- Template variable `{{name}}` in Cargo.toml for easy project naming when using as a GitHub template

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (edition 2024 or later)
- Cargo (comes with Rust)

## Building and Running

1. Build the project:
   ```bash
   cargo build
   ```

2. Run the project:
   ```bash
   cargo run
   ```

3. Build optimized release version:
   ```bash
   cargo build --release
   ```

## Using as a GitHub Template

When you create a new repository from this template, the `{{name}}` variable in `Cargo.toml` will be automatically replaced with your new repository name, making it easy to start a new Rust project.

## Example Output

```
Hello World - 2025-11-22 19:49:12
```

(Note: The output will be colorized in the terminal)
