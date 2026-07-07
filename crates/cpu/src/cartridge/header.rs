use super::CartridgeError;

pub struct Header {
    pub cart_type: CartType,
    pub rom_size: RomSize,
    pub ram_size: RamSize,
}

impl Header {
    #[must_use]
    pub fn new_test() -> Self {
        Self {
            cart_type: CartType::Test,
            rom_size: 0.try_into().expect("Conversion failed"),
            ram_size: 0.try_into().expect("Conversion failed"),
        }
    }

    #[must_use]
    pub fn new_rom_only() -> Self {
        Self {
            cart_type: CartType::RomOnly,
            rom_size: 0.try_into().expect("Conversion failed"),
            ram_size: 0.try_into().expect("Conversion failed"),
        }
    }
}

impl TryFrom<&[u8]> for Header {
    type Error = CartridgeError;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        let h = Self {
            cart_type: value[0x0147].try_into()?,
            rom_size: value[0x0148].try_into()?,
            ram_size: value[0x0149].try_into()?,
        };

        Ok(h)
    }
}

pub enum CartType {
    Test,
    RomOnly,
}

impl TryFrom<u8> for CartType {
    type Error = CartridgeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        let t = match value {
            0x00 => Self::RomOnly,
            _ => {
                return Err(CartridgeError::HeaderParseError(format!(
                    "Invalid/unsupported CartType: {value:02X}"
                )));
            }
        };

        Ok(t)
    }
}

pub struct RomSize {
    pub size: u32,
    pub banks: u32,
}

impl TryFrom<u8> for RomSize {
    type Error = CartridgeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        let t = match value {
            0x00 => Self {
                size: 0x8000 * (1 << value),
                banks: 2,
            },
            _ => {
                return Err(CartridgeError::HeaderParseError(format!(
                    "Invalid/unsupported RomSize designation: {value:02X}"
                )));
            }
        };

        Ok(t)
    }
}

pub struct RamSize {
    pub size: u32,
    pub banks: u32,
}

impl TryFrom<u8> for RamSize {
    type Error = CartridgeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        let t = match value {
            0x00 | 0x01 => Self { size: 0, banks: 0 },
            _ => {
                return Err(CartridgeError::HeaderParseError(format!(
                    "Invalid/unsupported RamSize designation: {value:02X}"
                )));
            }
        };

        Ok(t)
    }
}
