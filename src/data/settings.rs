//! Per-instance launch settings stored in `instance.cfg` (`[General]`).
//!
//! Key names match PrismLauncher's own, so the GUI and the TUI edit the same
//! values. Each group is enabled by an `Override*` flag, like in Prism's
//! instance settings dialog.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingKind {
    /// `true` / `false`
    Toggle,
    /// Free text
    Text,
    /// Non-negative integer
    Number,
}

pub struct SettingDef {
    /// Section heading shown above this row (only on the first row of a section).
    pub section: Option<&'static str>,
    pub key: &'static str,
    pub label: &'static str,
    pub kind: SettingKind,
    /// The `Override*` toggle that must be on for this value to take effect.
    pub gate: Option<&'static str>,
}

const fn def(
    section: Option<&'static str>,
    key: &'static str,
    label: &'static str,
    kind: SettingKind,
    gate: Option<&'static str>,
) -> SettingDef {
    SettingDef {
        section,
        key,
        label,
        kind,
        gate,
    }
}

use SettingKind::{Number, Text, Toggle};

pub const SETTINGS: &[SettingDef] = &[
    def(
        Some("Java"),
        "OverrideJavaLocation",
        "Override Java path",
        Toggle,
        None,
    ),
    def(
        None,
        "JavaPath",
        "Java path",
        Text,
        Some("OverrideJavaLocation"),
    ),
    def(
        Some("Memory"),
        "OverrideMemory",
        "Override memory",
        Toggle,
        None,
    ),
    def(
        None,
        "MinMemAlloc",
        "Minimum (MiB)",
        Number,
        Some("OverrideMemory"),
    ),
    def(
        None,
        "MaxMemAlloc",
        "Maximum (MiB)",
        Number,
        Some("OverrideMemory"),
    ),
    def(
        Some("JVM arguments"),
        "OverrideJavaArgs",
        "Override JVM arguments",
        Toggle,
        None,
    ),
    def(None, "JvmArgs", "Arguments", Text, Some("OverrideJavaArgs")),
    def(
        Some("Custom commands"),
        "OverrideCommands",
        "Override commands",
        Toggle,
        None,
    ),
    def(
        None,
        "PreLaunchCommand",
        "Pre-launch",
        Text,
        Some("OverrideCommands"),
    ),
    def(
        None,
        "WrapperCommand",
        "Wrapper",
        Text,
        Some("OverrideCommands"),
    ),
    def(
        None,
        "PostExitCommand",
        "Post-exit",
        Text,
        Some("OverrideCommands"),
    ),
    def(
        Some("Window"),
        "OverrideWindow",
        "Override window",
        Toggle,
        None,
    ),
    def(
        None,
        "LaunchMaximized",
        "Start maximized",
        Toggle,
        Some("OverrideWindow"),
    ),
    def(
        None,
        "MinecraftWinWidth",
        "Width",
        Number,
        Some("OverrideWindow"),
    ),
    def(
        None,
        "MinecraftWinHeight",
        "Height",
        Number,
        Some("OverrideWindow"),
    ),
];

/// Parse a number setting. Empty input is rejected; Prism expects an integer.
pub fn parse_number(input: &str) -> Result<u32, String> {
    input
        .trim()
        .parse::<u32>()
        .map_err(|_| "Enter a whole number".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_gate_is_a_toggle_defined_earlier() {
        for (i, s) in SETTINGS.iter().enumerate() {
            if let Some(gate) = s.gate {
                let pos = SETTINGS.iter().position(|d| d.key == gate).unwrap();
                assert!(pos < i);
                assert_eq!(SETTINGS[pos].kind, SettingKind::Toggle);
            }
        }
    }

    #[test]
    fn number_parsing() {
        assert_eq!(parse_number(" 4096 "), Ok(4096));
        assert!(parse_number("").is_err());
        assert!(parse_number("-1").is_err());
        assert!(parse_number("4g").is_err());
    }
}
