use ratatui::style::Color;

/// Catppuccin Mocha color palette
#[allow(dead_code)]
pub mod colors {
    use super::Color;

    // Base colors
    pub const BASE: Color = Color::Rgb(30, 30, 46);
    pub const MANTLE: Color = Color::Rgb(24, 24, 37);
    pub const CRUST: Color = Color::Rgb(17, 17, 27);

    // Surface colors
    pub const SURFACE0: Color = Color::Rgb(49, 50, 68);
    pub const SURFACE1: Color = Color::Rgb(69, 71, 90);
    pub const SURFACE2: Color = Color::Rgb(88, 91, 112);

    // Overlay colors
    pub const OVERLAY0: Color = Color::Rgb(108, 112, 134);
    pub const OVERLAY1: Color = Color::Rgb(127, 132, 156);
    pub const OVERLAY2: Color = Color::Rgb(147, 153, 178);

    // Text colors
    pub const TEXT: Color = Color::Rgb(205, 214, 244);
    pub const SUBTEXT0: Color = Color::Rgb(166, 173, 200);
    pub const SUBTEXT1: Color = Color::Rgb(186, 194, 222);

    // Accent colors
    pub const ROSEWATER: Color = Color::Rgb(245, 224, 220);
    pub const FLAMINGO: Color = Color::Rgb(242, 205, 205);
    pub const PINK: Color = Color::Rgb(245, 194, 231);
    pub const MAUVE: Color = Color::Rgb(203, 166, 247);
    pub const RED: Color = Color::Rgb(243, 139, 168);
    pub const MAROON: Color = Color::Rgb(235, 160, 172);
    pub const PEACH: Color = Color::Rgb(250, 179, 135);
    pub const YELLOW: Color = Color::Rgb(249, 226, 175);
    pub const GREEN: Color = Color::Rgb(166, 227, 161);
    pub const TEAL: Color = Color::Rgb(148, 226, 213);
    pub const SKY: Color = Color::Rgb(137, 220, 235);
    pub const SAPPHIRE: Color = Color::Rgb(116, 199, 236);
    pub const BLUE: Color = Color::Rgb(137, 180, 250);
    pub const LAVENDER: Color = Color::Rgb(180, 190, 254);
}

/// Semantic color aliases for UI elements
#[allow(dead_code)]
pub mod ui {
    use super::Color;
    use super::colors;

    /// Primary accent color for titles and selected items
    pub const PRIMARY: Color = colors::MAUVE;

    /// Secondary accent for active/enabled states
    pub const ACTIVE: Color = colors::GREEN;

    /// Search and highlight color
    pub const HIGHLIGHT: Color = colors::YELLOW;

    /// Error states and messages
    pub const ERROR: Color = colors::RED;

    /// Warning log level
    pub const WARNING: Color = colors::YELLOW;

    /// Info log level
    pub const INFO: Color = colors::BLUE;

    /// Mode indicator (vim/arrows)
    pub const MODE: Color = colors::MAUVE;

    /// Muted/secondary text
    pub const MUTED: Color = colors::OVERLAY0;

    /// Normal text color
    pub const TEXT: Color = colors::TEXT;

    /// Debug log level
    pub const DEBUG: Color = colors::OVERLAY0;

    /// Default panel borders
    pub const BORDER: Color = colors::SURFACE2;

    /// Selected row background
    pub const SELECTION_BG: Color = colors::SURFACE0;

    /// Dialog borders
    pub const DIALOG_BORDER: Color = colors::YELLOW;

    /// Help dialog border
    pub const HELP_BORDER: Color = colors::MAUVE;
}

/// True if the terminal advertises 24-bit colour support.
pub fn supports_truecolor() -> bool {
    use std::sync::OnceLock;
    static TRUECOLOR: OnceLock<bool> = OnceLock::new();
    *TRUECOLOR.get_or_init(|| {
        std::env::var("COLORTERM")
            .map(|v| v.contains("truecolor") || v.contains("24bit"))
            .unwrap_or(false)
    })
}

/// Rewrite RGB cells to the nearest colour the terminal can show
/// (256-colour palette, or the basic 16 if `TERM` has no 256color support).
pub fn downgrade_buffer(buf: &mut ratatui::buffer::Buffer) {
    let has_256 = std::env::var("TERM").is_ok_and(|t| t.contains("256"));
    let map = |c: Color| match c {
        Color::Rgb(r, g, b) if has_256 => Color::Indexed(rgb_to_256(r, g, b)),
        Color::Rgb(r, g, b) => rgb_to_16(r, g, b),
        other => other,
    };
    for cell in buf.content.iter_mut() {
        cell.fg = map(cell.fg);
        cell.bg = map(cell.bg);
    }
}

fn rgb_to_256(r: u8, g: u8, b: u8) -> u8 {
    // Greys use the 24-step ramp, everything else the 6x6x6 cube.
    if r.abs_diff(g) < 8 && g.abs_diff(b) < 8 {
        let avg = (r as u16 + g as u16 + b as u16) / 3;
        return match avg {
            0..=7 => 16,
            248..=255 => 231,
            _ => 232 + ((avg - 8) * 24 / 240) as u8,
        };
    }
    let q = |v: u8| ((v as u16 * 5 + 127) / 255) as u8;
    16 + 36 * q(r) + 6 * q(g) + q(b)
}

fn rgb_to_16(r: u8, g: u8, b: u8) -> Color {
    const PALETTE: [(Color, [i32; 3]); 16] = [
        (Color::Black, [0, 0, 0]),
        (Color::Red, [170, 0, 0]),
        (Color::Green, [0, 170, 0]),
        (Color::Yellow, [170, 85, 0]),
        (Color::Blue, [0, 0, 170]),
        (Color::Magenta, [170, 0, 170]),
        (Color::Cyan, [0, 170, 170]),
        (Color::Gray, [170, 170, 170]),
        (Color::DarkGray, [85, 85, 85]),
        (Color::LightRed, [255, 85, 85]),
        (Color::LightGreen, [85, 255, 85]),
        (Color::LightYellow, [255, 255, 85]),
        (Color::LightBlue, [85, 85, 255]),
        (Color::LightMagenta, [255, 85, 255]),
        (Color::LightCyan, [85, 255, 255]),
        (Color::White, [255, 255, 255]),
    ];
    let target = [r as i32, g as i32, b as i32];
    PALETTE
        .iter()
        .min_by_key(|(_, p)| (0..3).map(|i| (p[i] - target[i]).pow(2)).sum::<i32>())
        .map(|(c, _)| *c)
        .unwrap_or(Color::Reset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_downgrade_basics() {
        assert_eq!(rgb_to_256(255, 255, 255), 231);
        assert_eq!(rgb_to_256(255, 0, 0), 196);
        assert_eq!(rgb_to_16(0, 0, 0), Color::Black);
        assert_eq!(rgb_to_16(250, 250, 250), Color::White);
    }
}
