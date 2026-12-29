pub mod config {

    use clap::Parser;
    use std::path::PathBuf;

    #[derive(Parser, Debug)]
    #[command(version, about, long_about = None)]
    struct Args {
        #[arg(
            name = "input-file",
            short,
            long,
            value_name = "INPUT FILE PATH",
            help = "The input file path."
        )]
        input_file: Option<PathBuf>,

        #[arg(
            name = "output-file",
            short,
            long,
            value_name = "OUTPUT FILE PATH",
            default_value = "./out.img",
            help = "The output file path."
        )]
        output_file: PathBuf,

        #[arg(
            name = "progress-file",
            short,
            long,
            value_name = "PROGRESS FILE PATH",
            default_value = "./progress.json",
            help = "The path of the file that discloner should use to store the cloning progress."
        )]
        progress_file: PathBuf,

        #[arg(
            name = "block-size",
            short,
            long,
            value_name = "SIZE",
            default_value_t = "4096".to_string(),
            help = "The amount of bits (N) that discloner will copy at a time.\n\
                    The suffix tells the program how much memory it needs to allocate\n\
                    and may have the following values:\n\
                    K = (N * 1024), KB = K, KiB = K,\n\
                    M = (N * 1024 * 1024), MB = M, MiB = M,\n\
                    G = (N * 1024 * 1024 * 1024), GB = G, GiB = G."
        )]
        block_size: String,

        #[arg(
            name = "count",
            short,
            long,
            value_name = "COUNT",
            default_value_t = 0,
            help = "The amount of blocks to be cloned."
        )]
        count: u64,

        #[arg(
            name = "skip",
            short,
            long,
            value_name = "SKIP",
            default_value_t = 0,
            help = "The amount of blocks to skip before start cloning."
        )]
        skip: u64,

        #[arg(
            name = "append",
            short,
            long,
            default_value_t = false,
            help = "Append the read bytes from [INPUT FILE] into the end of [OUTPUT FILE]."
        )]
        append: bool,

        #[arg(
            name = "resume",
            short,
            long,
            default_value_t = false,
            help = "Resume clonning using the [PROGRESS FILE]."
        )]
        resume: bool,
    }

    #[derive(Debug, Clone)]
    pub struct Options {
        pub input_file_path: Option<PathBuf>,
        pub output_file_path: PathBuf,
        pub progress_file_path: PathBuf,

        pub block_size_bytes: usize,
        pub count: u64,
        pub skip: u64, // Blocks to be skipped before start reading.

        pub append: bool,
        pub resume: bool,
    }

    impl From<Args> for Options {
        fn from(args: Args) -> Self {
            Self {
                input_file_path: args.input_file,
                output_file_path: args.output_file,
                progress_file_path: args.progress_file,
                block_size_bytes: parse_block_size_string(args.block_size),
                count: args.count,
                skip: args.skip,
                append: args.append,
                resume: args.resume,
            }
        }
    }

    impl Options {
        pub fn parse_args() -> Self {
            Args::parse().into()
        }
    }

    // Utils.
    fn parse_block_size_string(s: String) -> usize {
        if s.is_empty() {
            panic!("Size string should not be empty.");
        }

        let mut number_string = String::new();
        let mut suffix = String::new();

        let sanitized_size_string = s.trim().to_lowercase();

        for c in sanitized_size_string.chars() {
            if c.is_alphabetic() {
                suffix.push(c);
            } else if c.is_numeric() {
                number_string.push(c);
            } else {
                panic!("Size string should only contain alphabetic digits.");
            }
        }

        let size_number = number_string.parse::<usize>().unwrap_or(4096);

        match suffix.as_str() {
            "" => size_number,
            "k" | "kb" | "kib" => size_number * 1024,
            "m" | "mb" | "mib" => size_number * 1024 * 1024,
            "g" | "gb" | "gib" => size_number * 1024 * 1024 * 1024,
            _ => {
                panic!("Invalid size string: {}.", s);
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_parse_block_size_string_valid_values() {
            // Bits.
            assert_eq!(parse_block_size_string("8".to_string()), 8);

            // Kilobytes.
            assert_eq!(parse_block_size_string("512KB".to_string()), 524_288);
            assert_eq!(parse_block_size_string("512KiB".to_string()), 524_288);
            assert_eq!(parse_block_size_string("512K".to_string()), 524_288);

            // This actually works LOL
            assert_eq!(parse_block_size_string("51K2".to_string()), 524_288);

            // Megabytes.
            assert_eq!(parse_block_size_string("512MB".to_string()), 536_870_912);
            assert_eq!(parse_block_size_string("512MiB".to_string()), 536_870_912);
            assert_eq!(parse_block_size_string("512M".to_string()), 536_870_912);

            // Gygabytes.
            assert_eq!(
                parse_block_size_string("512GB".to_string()),
                549_755_813_888
            );
            assert_eq!(
                parse_block_size_string("512GiB".to_string()),
                549_755_813_888
            );
            assert_eq!(parse_block_size_string("512G".to_string()), 549_755_813_888);
        }

        #[test]
        #[should_panic = "Size string should not be empty"]
        fn test_parse_block_size_string_empty_strign() {
            parse_block_size_string("".to_string());
        }

        #[test]
        #[should_panic = "Size string should only contain alphabetic digits."]
        fn test_parse_block_size_string_invalid_chars() {
            parse_block_size_string("[1024K]".to_string());
        }

        #[test]
        #[should_panic = "Invalid size string"]
        fn test_parse_block_size_string_invalid_string() {
            parse_block_size_string("abc".to_string());
        }
    }
}
