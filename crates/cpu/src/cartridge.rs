mod errors;
mod header;

pub use errors::CartridgeError;
pub use header::*;

pub const CART_ADDR_ROM_START: u16 = 0x0000;
pub const CART_ADDR_ROM_END: u16 = 0x7FFF;
pub const CART_ADDR_RAM_START: u16 = 0xA000;
pub const CART_ADDR_RAM_END: u16 = 0xBFFF;
pub const CART_ADDR_HEADER_START: u16 = 0x0100;
pub const CART_ADDR_HEADER_END: u16 = 0x014F;

pub enum Cartridge {
    Test { header: Header, bytes: Vec<u8> },
    RomOnly { header: Header, bytes: Vec<u8> },
}

#[allow(clippy::match_same_arms)]
impl Cartridge {
    pub fn new(bytes: Vec<u8>) -> Result<Self, CartridgeError> {
        let header = Header::try_from(bytes.as_slice())?;

        assert!(bytes.len() <= header.rom_size.size as usize);

        Ok(Self::new_from_header(header, bytes))
    }

    fn new_from_header(header: Header, bytes: Vec<u8>) -> Self {
        match header.cart_type {
            CartType::RomOnly => Self::RomOnly { header, bytes },
            CartType::Test => Self::Test { header, bytes },
        }
    }

    #[must_use]
    pub fn get(&self, addr: u16) -> u8 {
        match self {
            Self::RomOnly { bytes, .. } | Self::Test { bytes, .. } => match addr {
                CART_ADDR_ROM_START..=CART_ADDR_ROM_END => bytes[addr as usize],
                CART_ADDR_RAM_START..=CART_ADDR_RAM_END => 0xFF,
                _ => panic!("Unexpected cartridge read: [{addr:04X}]"),
            },
        }
    }

    pub fn set(&mut self, addr: u16, value: u8) {
        match self {
            Self::RomOnly { .. } | Self::Test { .. } => match addr {
                CART_ADDR_ROM_START..=CART_ADDR_ROM_END => {}
                CART_ADDR_RAM_START..=CART_ADDR_RAM_END => {}
                _ => panic!("Unexpected cartridge write: [{addr:04X}]=[{value:02X}]"),
            },
        }
    }
}

impl Default for Cartridge {
    fn default() -> Self {
        let header = Header::new_rom_only();
        let size = header.rom_size.size as usize;

        Self::RomOnly {
            header,
            bytes: vec![0; size],
        }
    }
}

impl TryFrom<Vec<u8>> for Cartridge {
    type Error = CartridgeError;

    fn try_from(value: Vec<u8>) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

#[cfg(test)]
impl Cartridge {
    #[must_use]
    pub fn new_test() -> Self {
        let h = Header::new_test();
        let size = h.rom_size.size as usize;

        Cartridge::new_from_header(h, vec![0; size])
    }

    #[must_use]
    pub fn init(mut self, values: &[(u16, u8)]) -> Self {
        for (addr, val) in values {
            self.write(*addr, *val);
        }
        self
    }

    fn write(&mut self, addr: u16, value: u8) {
        match self {
            Self::RomOnly { bytes, .. } | Self::Test { bytes, .. } => {
                bytes[addr as usize] = value;
            }
        }
    }
}
