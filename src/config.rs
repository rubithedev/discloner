pub mod config {

    use clap::Parser;
    use std::path::PathBuf;

    #[derive(Parser, Debug)]
    #[command(version, about, long_about = None)]
    struct Args {
        #[arg(name = "input-file", short, long, value_name = "INPUT FILE PATH")]
        input_file: PathBuf,

        #[arg(
            name = "output-file",
            short,
            long,
            value_name = "OUTPUT FILE PATH",
            default_value = "./out.img"
        )]
        output_file: PathBuf,

        #[arg(
            name = "progress-file",
            short,
            long,
            value_name = "PROGRESS FILE PATH",
            default_value = "./progress.json"
        )]
        progress_file: PathBuf,

        #[arg(
            name = "block-size",
            short,
            long,
            value_name = "SIZE",
            default_value_t = 4096
        )]
        block_size: usize,

        #[arg(name = "count", short, long, value_name = "COUNT", default_value_t = 0)]
        count: u64,

        #[arg(name = "skip", short, long, value_name = "SKIP", default_value_t = 0)]
        skip: u64,

        #[arg(
            name = "append",
            short,
            long,
            default_value_t = false,
            help = "Append the read bytes from [INPUT FILE] into the end of [OUTPUT FILE]."
        )]
        append: bool,
    }

    #[derive(Debug, Clone)]
    pub struct Options {
        pub input_file_path: PathBuf,
        pub output_file_path: PathBuf,
        pub progress_file_path: PathBuf,

        pub block_size_bytes: usize,
        pub count: u64,
        pub skip: u64, // Blocks to be skipped before start reading.

        pub append: bool,
    }

    impl From<Args> for Options {
        fn from(args: Args) -> Self {
            Self {
                input_file_path: args.input_file,
                output_file_path: args.output_file,
                progress_file_path: args.progress_file,
                block_size_bytes: args.block_size,
                count: args.count,
                skip: args.skip,
                append: args.append,
            }
        }
    }

    impl Options {
        pub fn parse_args() -> Self {
            Args::parse().into()
        }
    }
}
