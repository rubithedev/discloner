use cloner::cloner::Cloner;
use config::config::Options;
use progress::progress::Progress;
// use tui::tui::Tui;

use color_eyre::eyre::Result;

use std::error::Error;

pub mod cloner;
pub mod config;
pub mod progress;
pub mod tui;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    color_eyre::install()?;

    let options = Options::parse_args();
    let mut progress = Progress::new(&options).await;
    let mut cloner = Cloner::new(&options, &mut progress).await?;

    cloner.clone().await?;

    Ok(())
}
