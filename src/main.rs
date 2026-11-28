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
            hide_until_exit(&mut app, &mut terminal, &mut events, &id)?;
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
/// restore the TUI once the game has exited.
///
/// The launcher process is not a reliable signal (it may hand off to an already
/// running PrismLauncher and exit, or stay open after the game closes), so this
/// polls for the game's Java process like the normal running-state tracking does.
fn hide_until_exit(
    app: &mut App,
    terminal: &mut Terminal,
    events: &mut EventStream,
    instance_id: &str,
) -> Result<()> {
    terminal.suspend()?;
    println!("Launched {instance_id}; prism-tui will return when the game exits.");
    while app.running_instances.contains_key(instance_id) {
        std::thread::sleep(Duration::from_secs(1));
        update::poll_running_instances(app);
    }
    terminal.resume()?;
    events.drain();
    Ok(())
}
