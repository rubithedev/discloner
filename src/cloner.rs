pub mod cloner {

    use crate::config::config::Options;

    use bytes::BytesMut;
    use tokio::fs::{File, OpenOptions};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    pub struct Cloner {
        // TODO: Create a channel handler to send the progress
        // to the TUI.
        // tx: tokio::async::...
        buffer: BytesMut,
        input_file: File,
        output_file: File,
        progress_file: File,

        block_size_bytes: usize,
        blocks_to_copy: u64,
        copied_blocks_count: u64,

        skip: u64,
    }

    impl Cloner {
        pub async fn new(options: &Options) -> Self {
            let input_file = match File::open(options.input_file_path.clone()).await {
                Ok(file) => file,
                Err(error) => {
                    panic!("Could not open input file: {}", error);
                }
            };

            let output_file = OpenOptions::new()
                .write(true)
                .append(false) // TODO: Make it configurable.
                .create(true)
                .open(options.output_file_path.clone())
                .await
                .expect("Clould not load or create the OUTPUT_FILE");

            let progress_file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .open(options.progress_file_path.clone())
                .await
                .expect("Could not load or create the PROGRESS_FILE");

            let buffer = BytesMut::with_capacity(options.block_size_bytes.clone());

            Self {
                buffer: buffer,
                input_file: input_file,
                output_file: output_file,
                progress_file: progress_file,
                block_size_bytes: options.block_size_bytes,
                blocks_to_copy: options.count,
                skip: options.skip,
                copied_blocks_count: 0,
            }
        }

        pub async fn clone(&mut self) {
            assert!(
                self.buffer.capacity() >= self.block_size_bytes,
                "Allocated buffer is smaller than required bytes"
            );

            loop {
                let read_size = self
                    .input_file
                    .read_buf(&mut self.buffer)
                    .await
                    .expect("Could not read the file block");

                if read_size == 0 {
                    break;
                }

                let _write_size = self
                    .output_file
                    .write(&self.buffer)
                    .await
                    .expect("Write the bytes"); // I think I should handle this error.

                self.buffer.clear();
            }
        }
    }
}
