pub mod progress {

    use crate::config::config::Options;

    use log::warn;
    use serde::{Deserialize, Serialize};
    use tokio::{
        fs::{File, OpenOptions},
        io::{AsyncReadExt, AsyncWriteExt},
    };

    use std::error::Error;

    #[derive(Serialize, Deserialize, Debug, Default)]
    struct Status {
        current_seek_position: u64,
        block_size_bytes: usize,
        blocks_to_copy: u64,
        copied_blocks_count: u64,
    }

    pub struct Progress {
        progress_file: File,
        pub has_progress: bool,

        pub current_seek_position: u64,

        pub block_size_bytes: usize,
        pub blocks_to_copy: u64,
        pub copied_blocks_count: u64,
    }

    impl Progress {
        pub async fn new(options: &Options) -> Self {
            let progress_file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .open(options.progress_file_path.clone())
                .await
                .expect("Could not load or create the PROGRESS_FILE.");

            Self {
                progress_file: progress_file,
                current_seek_position: 0,
                block_size_bytes: 0,
                blocks_to_copy: 0,
                copied_blocks_count: 0,
                has_progress: false,
            }
        }

        pub async fn load_progress(&mut self) -> Result<(), Box<dyn Error>> {
            let mut file_content = String::new();
            self.progress_file.read_to_string(&mut file_content).await?;

            if file_content.is_empty() {
                self.has_progress = false;
                return Ok(());
            }

            let loaded_status: Result<Status, _> = serde_json::from_str(file_content.as_str());

            match loaded_status {
                Ok(status) => {
                    self.block_size_bytes = status.block_size_bytes;
                    self.copied_blocks_count = status.copied_blocks_count;
                    self.blocks_to_copy = status.blocks_to_copy;
                    self.current_seek_position = status.current_seek_position;
                    self.has_progress = true;
                }

                Err(error) => {
                    warn!("Could not parse the progress json: {}", error.to_string());
                    self.has_progress = false;
                }
            }

            Ok(())
        }

        pub async fn write_progress(&mut self) -> Result<(), Box<dyn Error>> {
            let status = Status {
                current_seek_position: self.current_seek_position,
                block_size_bytes: self.block_size_bytes,
                blocks_to_copy: self.blocks_to_copy,
                copied_blocks_count: self.copied_blocks_count,
            };

            let json_string = serde_json::to_string_pretty(&status)?;
            self.progress_file.write_all(json_string.as_bytes()).await?;

            Ok(())
        }
    }
}
