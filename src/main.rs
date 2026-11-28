mod actions;
mod app;
mod data;
mod error;
mod message;
mod theme;
mod tui;
mod update;
mod view;

use app::App;
use color_eyre::Result;
use data::{AppConfig, PrismConfig, find_prism_data_dir};
use message::Message;
use std::time::Duration;
use tui::{Event, EventStream, Terminal};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    let app_config = AppConfig::load();
    let data_dir = find_prism_data_dir(app_config.resolved_data_dir())?;
    let instances_dir = app_config.resolved_instances_dir();
    if let Some(ref dir) = instances_dir
        && !dir.exists()
    {
        return Err(error::PrismError::Config(format!(
            "Configured instances_dir does not exist: {}",
            dir.display()
        ))
        .into());
    }
    let config = PrismConfig::load(&data_dir, instances_dir)?;
    let mut app = App::new(config, app_config)?;
    let mut terminal = Terminal::new()?;
    let mut events = EventStream::new(Duration::from_millis(250));

    while app.running {
        terminal.draw(|frame| view::render(&mut app, frame))?;

        if let Some(id) = app.hide_request.take() {
            hide_until_exit(&mut app, &mut terminal, &id)?;
            continue;
        }

        if let Some(event) = events.next().await {
            let msg = match event {
                Event::Key(key) => Message::Key(key),
                Event::Mouse(mouse) => Message::Mouse(mouse),
                Event::Tick => Message::Tick,
                Event::Resize(_, _) => Message::Tick, // Trigger redraw
            };
            update::update(&mut app, msg);
        }
    }

    Ok(())
}

/// "Hide" launch behavior: give the terminal back while the game runs, then
/// restore the TUI once the launcher process for `instance_id` exits.
fn hide_until_exit(app: &mut App, terminal: &mut Terminal, instance_id: &str) -> Result<()> {
    let child = app
        .running_instances
        .get_mut(instance_id)
        .and_then(|r| r.child.take());

    if let Some(mut child) = child {
        terminal.suspend()?;
        println!("Launched {instance_id}; prism-tui will return when the game exits.");
        let _ = child.wait();
        terminal.resume()?;
    }
    app.running_instances.remove(instance_id);
    Ok(())
}
