mod config;
use config::config::Options;

fn main() {
    // Testdrive.
    let options = Options::parse_args();
    println!("Options {:#?}", options);
}
