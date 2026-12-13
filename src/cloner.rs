pub mod cloner {

    use crate::config::config::Options;

    use std::alloc::Layout;
    use std::alloc::alloc;

    use tokio::fs::{File, OpenOptions};

    pub struct Cloner {
        // TODO: Create a channel handler to send the progress
        // to the TUI.
        // tx: tokio::async::...

        // Gotta allocate my memory because I don't know if my
        // block will be small enough to be stored in the stack.
        block_buffer_ptr: *const u8,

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
                .append(true)
                .create(true)
                .open(options.output_file_path.clone())
                .await
                .unwrap();

            let progress_file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .open(options.progress_file_path.clone())
                .await
                .unwrap();

            let layout = match Layout::array::<u8>(options.block_size_bytes.clone()) {
                Ok(layout) => layout,
                Err(error) => {
                    panic!("Could not allocate the required memory block: {}", error);
                }
            };

            let ptr = unsafe { alloc(layout) };

            Self {
                block_buffer_ptr: ptr,
                input_file: input_file,
                output_file: output_file,
                progress_file: progress_file,
                block_size_bytes: options.block_size_bytes,
                blocks_to_copy: options.count,
                skip: options.skip,
                copied_blocks_count: 0,
            }
        }
    }
}
