use crate::ram::Ram;

pub const RAM_SIZE: u64 = 1024*1024*1024;
//kinda copied from rvemu for now its 1GiB of memory 

#[derive(Debug)]
pub struct Bus {
    pub ram: Ram,
}

impl Bus {
    pub fn new() -> Bus {
        Bus{
            ram: Ram::new(RAM_SIZE as usize)
        }
    }

    //for now will only talk to ram, other devices UART,CLINT whatever when the time comes,
    //each of those in its own files with own read/write bus just uses those functions
}
