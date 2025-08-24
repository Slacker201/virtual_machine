use std::collections::HashMap;




pub struct Memory {
    mem: HashMap<u32, Page>
}
impl Memory {
    pub fn new() -> Memory {
        Memory { mem: HashMap::new() }
    }
    pub fn get(&self, addr: u32) -> u8 {
        self.mem.get(&(addr >> 12)).map(|page| {
            page.get((addr & 0xFFF) as u16)
        }).unwrap_or(0)
    }
    pub fn get_u32(&self, addr: u32) -> u32 {
        let p1 = self.get(addr);
        let p2 = self.get(addr+1);
        let p3 = self.get(addr+2);
        let p4 = self.get(addr+3);

        u32::from_be_bytes([p1, p2, p3, p4])
    }
    pub fn set(&mut self, mem_addr: u32, value: u8) {
        self.mem.entry(mem_addr >> 12).or_insert(Page::new()).set((mem_addr & 0xFFF) as u16, value);
    }
    pub fn set_u32(&mut self, mem_addr: u32, value: u32) {
        let bytes: [u8; 4] = value.to_be_bytes();
        self.set(mem_addr, bytes[0]);
        self.set(mem_addr + 1, bytes[1]);
        self.set(mem_addr + 2, bytes[2]);
        self.set(mem_addr + 3, bytes[3]);
    }
}
pub struct Page {
    mem: [u8; 4096],
    _bitmask: u64,
}

impl Page {
    pub fn new() -> Page {
        Page { mem: [0; 4096], _bitmask: 0 }
    }
    pub fn get(&self, addr: u16) -> u8 {
        self.mem[addr.min(4095) as usize]
    }
    pub fn set(&mut self, addr: u16, value: u8) {
        self.mem[addr.min(4095) as usize] = value;
    }
}