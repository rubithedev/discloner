pub mod cloner {

    use crate::config::config::Options;

    use std::alloc::Layout;
    use std::alloc::alloc;

    pub struct Cloner {
        // Gotta allocate my memory because I don't know if my
        // block will be small enough to be stored in the stack.
        block_buffer_ptr: *const u8,
    }

    impl Cloner {
        pub fn new(options: &Options) -> Self {
            unsafe {
                println!("Allocating shit with {} bytes", options.block_size_bytes);
                let layout = match Layout::array::<u8>(options.block_size_bytes) {
                    Ok(layout) => layout,
                    Err(error) => {
                        panic!("Could not allocate the required memory block: {}", error);
                    }
                };

                let ptr = alloc(layout);

                Self {
                    block_buffer_ptr: ptr,
                }
            }
        }
    }
}
