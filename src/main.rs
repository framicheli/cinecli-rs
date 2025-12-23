use crossterm::event::{self, Event, KeyEventKind};
use std::time::Duration;
mod api;
mod app;
mod config;
mod magnets;
mod tui;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let cfg = config::load_config().unwrap_or_default();

    let mut terminal = tui::init()?;
    let _restore_guard = RestoreGuard;

    let mut app = app::App::new(cfg);

    let res = run(&mut terminal, &mut app).await;
    let terminal = terminal;
    tui::restore(terminal)?;
    res
}

struct RestoreGuard;
impl Drop for RestoreGuard {
    fn drop(&mut self) {
        tui::restore_best_effort();
    }
}

async fn run(terminal: &mut tui::Tui, app: &mut app::App) -> color_eyre::Result<()> {
    loop {
        terminal.draw(|f| app.draw(f))?;

        if event::poll(Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press && app.handle_key(key).await? {
                    return Ok(());
                }
            }
        }
    }
}
