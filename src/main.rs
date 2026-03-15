pub mod app;
pub mod config;
pub mod mcp;
pub mod skills;
pub mod tui;
pub mod ui;

use anyhow::Result;
use app::App;

fn main() -> Result<()> {
    let mut app = App::new()?;
    tui::run(&mut app)?;
    Ok(())
}
