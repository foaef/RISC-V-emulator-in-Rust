pub const RAM_SIZE: u64 = 1024*1024*1024;
//kinda copied from rvemu for now its 1GiB of memory 

#[derive(Debug)]
pub struct Ram {
    pub ram: Vec<u8>,
}

impl Ram {
    pub fn new(ram_size: usize) -> Ram {
        Ram { ram: vec![0; ram_size]}
    }

    // probably add own read/write functions and bus just calls these when talking to ram
}