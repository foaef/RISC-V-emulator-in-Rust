#[derive(Debug)]
pub struct Ram {
    pub ram: Vec<u8>
    size: usize
}

impl Ram {
    pub fn new(ram_size: uszie) -> Ram {
        Ram { ram: vec![0; ram_size], size: ram_size}
    }
}