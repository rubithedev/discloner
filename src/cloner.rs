pub mod cloner {

    use crate::config::config::Options;

    use bytes::BytesMut;
    use tokio::fs::{File, OpenOptions};
    use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt, SeekFrom};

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
            let mut input_file = match File::open(options.input_file_path.clone()).await {
                Ok(file) => file,
                Err(error) => {
                    panic!("Could not open input file: {}", error);
                }
            };

            if options.skip > 0 {
                let skip = options.skip * options.block_size_bytes as u64;
                let input_file_size = stream_size(&mut input_file).await;

                if skip >= input_file_size {
                    panic!("Skip bigger than the file.");
                }

                input_file
                    .seek(SeekFrom::Start(skip))
                    .await
                    .expect("Could not seek the skip from the input file");
            }

            let output_file = OpenOptions::new()
                .write(true)
                .append(options.append)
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

        async fn clone_next_block(&mut self) -> usize {
            let read_size = self
                .input_file
                .read_buf(&mut self.buffer)
                .await
                .expect("Couldn't read the next block.");

            if read_size == 0 {
                return 0;
            }

            let write_size = self
                .output_file
                .write(&self.buffer)
                .await
                .expect("Couldn't write the next block");

            if read_size != write_size {
                panic!(
                    "Read and writen size missmatch. read: {}, writen: {}",
                    read_size, write_size
                );
            }

            self.buffer.clear();

            read_size
        }

        pub async fn clone(&mut self) {
            assert!(
                self.buffer.capacity() >= self.block_size_bytes,
                "Allocated buffer is smaller than required bytes"
            );

            if self.blocks_to_copy > 0 {
                while self.copied_blocks_count <= self.blocks_to_copy {
                    self.clone_next_block().await;
                    self.copied_blocks_count += 1;
                }
            } else {
                loop {
                    if self.clone_next_block().await == 0 {
                        break;
                    }
                }
            }
        }
    }

    // Utils.
    async fn stream_size(stream: &mut File) -> u64 {
        stream.seek(SeekFrom::End(0)).await.unwrap();
        let size = stream.stream_position().await.unwrap();
        stream.rewind().await.unwrap();

        size
    }
}
