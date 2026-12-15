use cloner::cloner::Cloner;
use config::config::Options;

use color_eyre::eyre::Result;

pub mod cloner;
pub mod config;

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    let options = Options::parse_args();
    let mut cloner = Cloner::new(&options).await;

    cloner.clone().await;

    Ok(())
}
