pub const CART_ADDR_ROM_START: u16 = 0x0000;
pub const CART_ADDR_ROM_END: u16 = 0x7FFF;
pub const CART_ADDR_RAM_START: u16 = 0xA000;
pub const CART_ADDR_RAM_END: u16 = 0xBFFF;

pub enum Cartridge {
    NoMBC { bytes: Vec<u8> },
}

#[allow(clippy::match_same_arms)]
impl Cartridge {
    #[must_use]
    pub fn get(&self, addr: u16) -> u8 {
        match self {
            Self::NoMBC { bytes } => match addr {
                CART_ADDR_ROM_START..=CART_ADDR_ROM_END => bytes[addr as usize],
                CART_ADDR_RAM_START..=CART_ADDR_RAM_END => 0xFF,
                _ => panic!("Unexpected cartridge read: [{addr:04X}]"),
            },
        }
    }

    pub fn set(&mut self, addr: u16, value: u8) {
        match self {
            Self::NoMBC { .. } => match addr {
                CART_ADDR_ROM_START..=CART_ADDR_ROM_END => {}
                CART_ADDR_RAM_START..=CART_ADDR_RAM_END => {}
                _ => panic!("Unexpected cartridge write: [{addr:04X}] = [{value:02X}]"),
            },
        }
    }
}

#[cfg(test)]
impl Cartridge {
    #[must_use]
    pub fn init(mut self, values: &[(u16, u8)]) -> Self {
        for (addr, val) in values {
            self.write(*addr, *val);
        }
        self
    }

    fn write(&mut self, addr: u16, value: u8) {
        match self {
            Self::NoMBC { bytes } => {
                bytes[addr as usize] = value;
            }
        }
    }
}

impl Default for Cartridge {
    fn default() -> Self {
        Self::NoMBC {
            // 32768 bytes
            bytes: vec![0; 0x8000],
        }
    }
}
