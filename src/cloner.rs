pub mod cloner {

    use crate::config::config::Options;
    use crate::progress::progress::Progress;

    use bytes::BytesMut;
    use tokio::fs::{File, OpenOptions};
    use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt, SeekFrom};

    use std::error::Error;

    pub struct Cloner<'a> {
        progress: &'a mut Progress,

        buffer: BytesMut,
        input_file: File,
        output_file: File,

        block_size_bytes: usize,
        blocks_to_copy: u64,
        copied_blocks_count: u64,

        skip: u64,

        current_seek_position: u64,
    }

    impl<'a> Cloner<'a> {
        pub async fn new(
            options: &Options,
            progress: &'a mut Progress,
        ) -> Result<Self, Box<dyn Error>> {
            progress.load_progress().await?;

            let input_file_path = if options.resume {
                &progress.input_file_path
            } else {
                match &options.input_file_path {
                    Some(path) => path,
                    None => panic!("No INPUT FILE path in a new cloning session."),
                }
            };

            let output_file_path = if options.resume {
                &progress.output_file_path
            } else {
                &options.output_file_path
            };

            assert!(
                input_file_path != output_file_path,
                "Input and Output files path are the same."
            );

            let mut input_file = match File::open(input_file_path).await {
                Ok(file) => file,
                Err(error) => {
                    panic!("Could not open input file: {}", error);
                }
            };

            if options.skip > 0 {
                let skip = options.skip * options.block_size_bytes as u64;
                let input_file_size = stream_size(&mut input_file).await?;

                if skip >= input_file_size {
                    panic!("Skip bigger than the file.");
                }

                input_file
                    .seek(SeekFrom::Start(skip))
                    .await
                    .expect("Could not seek the skip from the input file");
            }

            let mut output_file = OpenOptions::new()
                .write(true)
                .append(options.append)
                .create(true)
                .open(output_file_path)
                .await
                .expect("Clould not load or create the OUTPUT_FILE");

            if progress.completed || (!options.resume && !options.append) {
                output_file.set_len(0).await?;
                output_file.rewind().await?;
            }

            let block_size_bytes = if options.resume {
                progress.block_size_bytes
            } else {
                options.block_size_bytes
            };

            let buffer = BytesMut::with_capacity(block_size_bytes);

            if progress.has_progress && options.resume {
                Ok(Self {
                    buffer: buffer,
                    input_file: input_file,
                    output_file: output_file,
                    block_size_bytes: progress.block_size_bytes,
                    blocks_to_copy: progress.blocks_to_copy,
                    skip: 0,
                    copied_blocks_count: progress.copied_blocks_count,
                    current_seek_position: progress.current_seek_position,
                    progress: progress,
                })
            } else {
                progress.input_file_path = input_file_path.to_path_buf();
                progress.output_file_path = output_file_path.to_path_buf();
                progress.current_seek_position = 0;
                progress.has_progress = true;
                progress.completed = false;

                Ok(Self {
                    buffer: buffer,
                    input_file: input_file,
                    output_file: output_file,
                    block_size_bytes: options.block_size_bytes,
                    blocks_to_copy: options.count,
                    skip: options.skip,
                    copied_blocks_count: 0,
                    current_seek_position: 0,
                    progress: progress,
                })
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
            self.output_file.flush().await.expect("Flush file content");

            if read_size != write_size {
                panic!(
                    "Read and writen size missmatch. read: {}, writen: {}",
                    read_size, write_size
                );
            }

            self.buffer.clear();

            read_size
        }

        pub async fn clone(&mut self) -> Result<(), Box<dyn Error>> {
            assert!(
                self.buffer.capacity() >= self.block_size_bytes,
                "Allocated buffer is smaller than required bytes"
            );

            if self.skip > 0 {
                self.input_file.seek(SeekFrom::Start(self.skip)).await?;
            }

            if self.current_seek_position != 0 {
                self.skip = 0;
                self.input_file
                    .seek(SeekFrom::Start(self.current_seek_position))
                    .await?;
                self.output_file.seek(SeekFrom::End(0)).await?;
            }

            if self.blocks_to_copy > 0 {
                while self.copied_blocks_count < self.blocks_to_copy {
                    self.clone_next_block().await;
                    self.copied_blocks_count += 1;
                    self.update_progress().await?;
                }
            } else {
                loop {
                    if self.clone_next_block().await == 0 {
                        break;
                    }
                    self.update_progress().await?;
                    self.copied_blocks_count += 1;
                }
            }

            self.end_cloning().await?;
            Ok(())
        }

        async fn update_progress(&mut self) -> Result<(), Box<dyn Error>> {
            self.progress.current_seek_position = self.input_file.stream_position().await?;
            self.progress.copied_blocks_count = self.copied_blocks_count;
            self.progress.write_progress().await?;

            Ok(())
        }

        async fn end_cloning(&mut self) -> Result<(), Box<dyn Error>> {
            self.output_file.sync_all().await?;

            self.progress.completed = true;
            self.progress.write_progress().await?;

            Ok(())
        }
    }

    // Utils.
    async fn stream_size(stream: &mut File) -> Result<u64, Box<dyn Error>> {
        stream.seek(SeekFrom::End(0)).await?;
        let size = stream.stream_position().await?;
        stream.rewind().await?;

        Ok(size)
    }
}
