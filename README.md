# prism-tui

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.92%2B-orange.svg)](https://www.rust-lang.org/)

A terminal user interface for [PrismLauncher](https://prismlauncher.org/) - manage and launch your Minecraft instances from the command line.

> **Disclaimer:** Early development. Windows is untested.

![Prism-TUI screenshot](assets/demo1.png)

## Features

- **Instance Management** - Browse all your PrismLauncher instances with version and mod loader info
- **Quick Launch** - Launch instances directly from the terminal
- **Server Management** - View, add, edit, and delete servers for any instance
- **Join on Launch** - Configure instances to auto-join a server when launched
- **Account Selection** - Switch between accounts before launching
- **Log Viewer** - Browse and read instance and launcher logs
- **Search** - Filter instances and accounts with incremental search
- **Vim-style Navigation** - `j/k` navigation with optional arrow key support

## Installation

### Arch Linux Packaging

Arch Linux package definitions live under:

- `packaging/aur/prism-tui-bin`
- `packaging/aur/prism-tui-git`

### From Source

```bash
# Clone the repository
git clone https://github.com/OneNoted/prism-tui.git
cd prism-tui

# Build and install
cargo install --path .
```

### Requirements

- Rust 1.92.0 or newer
- PrismLauncher installed with at least one instance

## Usage

```bash
prism-tui
```

The application automatically detects your PrismLauncher data directory.

### Keybindings

#### Global
| Key | Action |
|-----|--------|
| `q` | Quit |
| `?` | Show help |
| `Ctrl+T` | Toggle vim mode |

#### Instances Screen
| Key | Action |
|-----|--------|
| `j` / `k` or `Up` / `Down` | Navigate instances |
| `l` / `Enter` | Launch selected instance |
| `g` / `G` | Go to first / last instance |
| `gl` | Open launcher logs |
| `L` | Open instance logs |
| `s` | Open server list |
| `a` | Select account |
| `o` | Open instance folder |
| `e` | Instance settings (Java path, memory, JVM args, commands, window) |
| `r` | Rename instance |
| `c` | Copy instance |
| `m` | Move instance to a group (empty name removes it from groups) |
| `d` | Delete instance (asks for confirmation) |
| `/` | Search instances |

#### Servers Screen
| Key | Action |
|-----|--------|
| `j` / `k` | Navigate servers |
| `l` / `Enter` | Launch with selected server |
| `a` | Add new server |
| `e` | Edit server |
| `d` | Delete server |
| `J` | Toggle join-on-launch |
| `h` / `Esc` | Back |

#### Accounts Screen
| Key | Action |
|-----|--------|
| `j` / `k` | Navigate accounts |
| `l` / `Enter` | Select account |
| `h` / `Esc` | Back |
| `/` | Search accounts |

#### Logs Screen
| Key | Action |
|-----|--------|
| `j` / `k` | Navigate log files |
| `l` / `Enter` | View log content |
| `J` / `K` or `PageDown` / `PageUp` | Scroll content |
| `e` | Open in editor |
| `o` | Open logs folder |
| `h` / `Esc` | Back |

### Search

Press `/` to enter search mode. Type to filter the list incrementally. Press `Enter` to confirm or `Esc` to cancel.

## Configuration

### PrismLauncher Data Directory

prism-tui automatically detects your PrismLauncher data directory:

- **Linux**: `~/.local/share/PrismLauncher/` or Flatpak location
- **macOS**: `~/Library/Application Support/PrismLauncher/`
- **Windows**: `%APPDATA%/PrismLauncher/`

For custom or portable installations, you can override the data directory in two ways (checked in this order):

1. **Environment variable**: `PRISMLAUNCHER_DATA=/path/to/data prism-tui`
2. **Config file**: Set `data_dir` in the config (see below)

### Config File

prism-tui stores its settings in a TOML config file:

- **Linux**: `~/.config/prism-tui/config.toml`
- **macOS**: `~/Library/Application Support/prism-tui/config.toml`
- **Windows**: `%APPDATA%\prism-tui\config.toml`

```toml
default_sort = "Last Played"
sort_ascending = true
data_dir = "~/Games/PrismLauncher"          # optional, overrides auto-detection
instances_dir = "/mnt/ssd/mc-instances"     # optional, overrides instances path
launch_behavior = "keep"                    # "keep", "hide" (suspend TUI while the game runs) or "close"
prismlauncher_command = "flatpak run org.prismlauncher.PrismLauncher"  # optional
```

Sort and sort-direction preferences are saved automatically. Both `data_dir` and `instances_dir` support `~` tilde expansion.

- `data_dir` overrides the root PrismLauncher directory (affects accounts, logs, launcher config, and instances).
- `launch_behavior` mirrors Prism's launcher visibility: `keep` stays open, `hide` hands the terminal back until the game exits, `close` quits after launching. Press `B` on the instances screen to cycle it. Quitting while a game runs asks for confirmation and never kills the game.
- `prismlauncher_command` overrides the launcher command; by default `prismlauncher` is tried, then the Flatpak.
- `instances_dir` overrides only the instances path, useful when instances live on a separate drive or non-standard location. When unset, defaults to `<data_dir>/instances`.

## Architecture

prism-tui uses an Elm-style architecture with:

- **App state** (`src/app.rs`) - Central state management
- **Messages** (`src/message.rs`) - All possible actions
- **Update** (`src/update.rs`) - Message handlers and keybindings
- **Views** (`src/view/`) - UI rendering per screen

## Contributing

Contributions are welcome! Please feel free to submit issues and pull requests.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- [PrismLauncher](https://prismlauncher.org/) - The launcher this TUI interfaces with
- [Ratatui](https://ratatui.rs/) - Terminal UI framework
