pub mod progress {

    use crate::config::config::Options;

    use log::warn;
    use serde::{Deserialize, Serialize};
    use tokio::{
        fs::{File, OpenOptions},
        io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt},
    };

    use std::{error::Error, path::PathBuf};

    #[derive(Serialize, Deserialize, Debug, Default)]
    struct Status {
        input_file_path: PathBuf,
        output_file_path: PathBuf,
        current_seek_position: u64,
        block_size_bytes: usize,
        blocks_to_copy: u64,
        copied_blocks_count: u64,
        completed: bool,
    }

    pub struct Progress {
        progress_file: File,

        pub input_file_path: PathBuf,
        pub output_file_path: PathBuf,

        pub has_progress: bool,

        pub current_seek_position: u64,

        pub block_size_bytes: usize,
        pub blocks_to_copy: u64,
        pub copied_blocks_count: u64,

        pub completed: bool,
    }

    impl Progress {
        pub async fn new(options: &Options) -> Self {
            let progress_file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .append(false)
                .open(options.progress_file_path.clone())
                .await
                .expect("Could not load or create the PROGRESS_FILE.");

            let input_file_path = match &options.input_file_path {
                Some(path) => path,
                None => &PathBuf::default(),
            };

            Self {
                input_file_path: input_file_path.clone(),
                output_file_path: options.output_file_path.clone(),
                progress_file: progress_file,
                current_seek_position: 0,
                block_size_bytes: options.block_size_bytes,
                blocks_to_copy: options.count,
                copied_blocks_count: 0,
                completed: false,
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
                    self.input_file_path = status.input_file_path;
                    self.output_file_path = status.output_file_path;
                    self.block_size_bytes = status.block_size_bytes;
                    self.copied_blocks_count = status.copied_blocks_count;
                    self.blocks_to_copy = status.blocks_to_copy;
                    self.current_seek_position = status.current_seek_position;
                    self.completed = status.completed;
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
                input_file_path: self.input_file_path.clone(),
                output_file_path: self.output_file_path.clone(),
                current_seek_position: self.current_seek_position,
                block_size_bytes: self.block_size_bytes,
                blocks_to_copy: self.blocks_to_copy,
                copied_blocks_count: self.copied_blocks_count,
                completed: self.completed,
            };

            let mut json_string = serde_json::to_string_pretty(&status)?;
            json_string.push('\n');

            self.progress_file.set_len(0).await?;
            self.progress_file.rewind().await?;
            self.progress_file.write_all(json_string.as_bytes()).await?;
            self.progress_file.flush().await?;
            Ok(())
        }
    }
}
