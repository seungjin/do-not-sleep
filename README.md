# do-not-sleep

A lightweight Rust CLI tool that keeps your Linux system awake by acquiring a sleep/idle inhibitor lock via the native D-Bus interface (`org.freedesktop.login1`).

It prevents the system from entering sleep or idle mode for a specified duration, showing a visual countdown progress bar, and giving you the option to extend the sleep inhibition when the timer expires.

*(The original Bash version of this tool can be found [here](https://gist.github.com/seungjin/da36bcffa5e6033c102215360fc74d2c).)*

## Features

- **Native D-Bus Integration:** Directly calls `org.freedesktop.login1.Manager.Inhibit` without relying on external system commands.
- **Visual Countdown:** Features a beautiful CLI progress bar with dynamic color transitions (Green -> Yellow -> Red) depending on the remaining time.
- **Graceful Interruption:** Handles `Ctrl+C` cleanly to restore default system behavior immediately.
- **Interactive Extension Prompt:** When time runs out, prompts you to easily extend the lock for another duration.
- **Command-line Arguments:** Easy duration specification, help menus, and version flags.

## Installation

Ensure you have Rust and Cargo installed:

```bash
# Clone the repository
git clone https://github.com/<username>/do-not-sleep.git
cd do-not-sleep

# Build the project
cargo build --release
```

## Usage

```bash
do-not-sleep [duration]
```

### Duration Formats
- `s`: Seconds (e.g., `30s`)
- `m`: Minutes (e.g., `15m`)
- `h`: Hours (e.g., `2h` - default if no unit is provided)
- `d`: Days (e.g., `1d`)

### Examples

```bash
# Keep awake for the default of 2 hours
do-not-sleep

# Keep awake for 45 minutes
do-not-sleep 45m

# Keep awake for 10 seconds
do-not-sleep 10s

# Show version
do-not-sleep --version

# Show help
do-not-sleep --help
```

## Development

This project includes a `justfile` for common development commands. If you have `just` installed, you can use:

- `just build` - Build the project in debug mode
- `just run [args]` - Run the project with arguments
- `just check` - Check the project for compilation errors
- `just lint` - Run Clippy checks
- `just fmt` - Format the codebase

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
