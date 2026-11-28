use crate::app::{App, ClickAction};
use crate::data::settings::{SETTINGS, SettingKind};
use crate::message::Message;
use crate::theme::ui;
use crate::view::{render_footer_bar, truncate};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, List, ListItem};

pub fn render(app: &mut App, frame: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(area);

    render_settings(app, frame, chunks[0]);

    let keys = [
        ("j/k", "Nav", None),
        ("Enter/Space", "Edit/Toggle", Some(Message::ActivateSetting)),
        ("h/Esc", "Back", Some(Message::Back)),
        ("q", "Quit", Some(Message::Quit)),
    ];
    render_footer_bar(app, frame, chunks[1], &keys);
}

fn render_settings(app: &mut App, frame: &mut Frame, area: Rect) {
    let name = app
        .selected_instance()
        .map(|i| i.name.clone())
        .unwrap_or_default();
    let inner_height = area.height.saturating_sub(2) as usize;
    let value_width = (area.width as usize).saturating_sub(34).max(8);

    // One display line per heading and per setting; remember where each setting lands.
    let mut lines: Vec<ListItem> = Vec::new();
    let mut setting_line: Vec<usize> = Vec::new();
    for (i, def) in SETTINGS.iter().enumerate() {
        if let Some(section) = def.section {
            lines.push(ListItem::new(Line::from(Span::styled(
                format!(" {}", section),
                Style::default().fg(ui::HIGHLIGHT).bold(),
            ))));
        }
        setting_line.push(lines.len());

        let value = app.settings_values.get(def.key).map(String::as_str);
        let active = def
            .gate
            .is_none_or(|g| app.settings_values.get(g).map(String::as_str) == Some("true"));
        let shown = match def.kind {
            SettingKind::Toggle => if value == Some("true") { "[x]" } else { "[ ]" }.to_string(),
            _ => match value {
                Some(v) if !v.is_empty() => truncate(v, value_width),
                _ => "(default)".to_string(),
            },
        };

        let selected = i == app.selected_setting;
        let mut style = if active || def.gate.is_none() {
            Style::default()
        } else {
            Style::default().fg(ui::MUTED)
        };
        if selected {
            style = style.fg(ui::PRIMARY).add_modifier(Modifier::BOLD);
        }
        let prefix = if selected { " > " } else { "   " };
        let indent = if def.gate.is_some() { "  " } else { "" };
        lines.push(ListItem::new(Line::from(Span::styled(
            format!("{prefix}{indent}{:<24} {}", def.label, shown),
            style,
        ))));
    }

    // Keep the selected row in view without moving the viewport otherwise, so
    // the row under the mouse is the same for both clicks of a double-click.
    let selected_line = setting_line.get(app.selected_setting).copied().unwrap_or(0);
    let has_heading = SETTINGS
        .get(app.selected_setting)
        .is_some_and(|d| d.section.is_some());
    let top_line = if has_heading {
        selected_line.saturating_sub(1)
    } else {
        selected_line
    };
    let offset = stable_offset(
        app.settings_offset,
        top_line,
        selected_line,
        lines.len(),
        inner_height,
    );
    app.settings_offset = offset;

    // Click regions for visible setting rows.
    for (i, &line) in setting_line.iter().enumerate() {
        if line < offset || line - offset >= inner_height {
            continue;
        }
        let rect = Rect {
            x: area.x + 1,
            y: area.y + 1 + (line - offset) as u16,
            width: area.width.saturating_sub(2),
            height: 1,
        };
        app.register_click(rect, ClickAction::SelectItem(i));
    }

    let visible: Vec<ListItem> = lines.into_iter().skip(offset).collect();
    let list = List::new(visible).block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!("Settings: {name}")),
    );
    frame.render_widget(list, area);
}

/// Viewport start that keeps `top..=bottom` visible, moving as little as possible.
fn stable_offset(prev: usize, top: usize, bottom: usize, total: usize, height: usize) -> usize {
    let max = total.saturating_sub(height);
    let mut offset = prev.min(max);
    if top < offset {
        offset = top;
    } else if bottom >= offset + height {
        offset = bottom + 1 - height;
    }
    offset.min(max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_only_moves_when_selection_leaves_it() {
        assert_eq!(stable_offset(0, 3, 3, 30, 10), 0);
        assert_eq!(stable_offset(5, 8, 8, 30, 10), 5);
        assert_eq!(stable_offset(5, 2, 2, 30, 10), 2);
        assert_eq!(stable_offset(5, 20, 20, 30, 10), 11);
        assert_eq!(stable_offset(25, 3, 3, 12, 10), 2);
    }

    #[test]
    fn long_unicode_values_truncate_safely() {
        let value = format!("-Dname={}é{}", "a".repeat(35), "b".repeat(4));
        let out = truncate(&value, 46);
        assert!(out.chars().count() <= 46);
        assert_eq!(truncate("héllo wörld", 6), "héllo…");
    }
}
