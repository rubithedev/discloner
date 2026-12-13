use cloner::cloner::Cloner;
use config::config::Options;

pub mod cloner;
pub mod config;

#[tokio::main]
async fn main() {
    let options = Options::parse_args();
    let _cloner = Cloner::new(&options).await;
}
