use cloner::cloner::Cloner;
use config::config::Options;

pub mod cloner;
pub mod config;

fn main() {
    // Testdrive.
    let options = Options::parse_args();
    let cloner = Cloner::new(&options);
}
