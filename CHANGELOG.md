# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `launch_behavior` setting (`keep`/`hide`/`close`, cycle with `B`) like Prism's launcher visibility
- `prismlauncher_command` setting and automatic Flatpak fallback
- Confirmation when quitting while a game is running

- Instance management: rename (`r`), copy (`c`), change group (`m`) and delete (`d`), editing `instance.cfg` / `instgroups.json` so changes show up in PrismLauncher

- Instance settings screen (`e`): Java path, memory, JVM arguments, pre-launch/wrapper/post-exit commands and window size, with Prism's per-group override toggles

### Fixed

- Toggling join-on-launch no longer lowercases every key in `instance.cfg` (it was rewritten through a case-insensitive ini parser, which turned e.g. `JavaPath` into `javapath`)

- Launched games now run in their own process group so closing the TUI or terminal does not kill them
- Killing an instance before its Java process is detected now stops the launcher; the instance stays marked running until the process has really exited (a second `x` force-kills)
- `hide` mode waits for the game (Java) process rather than the launcher process, and a launcher that exits with an error is reported instead of lingering as "running"
- `prismlauncher_command` supports quoted paths and arguments
- Instance process matching no longer confuses `Foo` with `Foo2`; launch detection waits up to 3 minutes

## [0.3.0] - 2026-04-13

### Changed

- Pinned the GitHub release workflow to Rust 1.92.0 and `--locked` builds for release artifacts

## [0.2.0] - 2026-02-19

### Added

- Separate `instances_dir` config option for Prism instances stored outside the main PrismLauncher data directory

### Changed

- `instances_dir` validation now runs alongside `data_dir` validation for consistent startup errors

## [0.1.0] - 2025-01-24

### Added

- Initial release of prism-tui
- Instance browsing with groups, versions, and mod loader information
- Instance launching with optional server auto-join
- Server management (add, edit, delete servers per instance)
- Join-on-launch configuration for servers
- Account selection and switching
- Log viewer for instance and launcher logs
- Incremental search for instances and accounts
- Vim-style keybindings with toggle for arrow key mode
- Help screen with keybinding reference
