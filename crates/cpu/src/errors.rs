//! Gejmboj CPU related errors

use std::{error::Error, fmt::Display};

use crate::{cartridge::CartridgeError, registers::SingleRegister};

#[derive(Debug, PartialEq, Eq)]
pub enum CpuError {
    Error(String),
    UnsupportedSingleRegister(SingleRegister),
    UnknownInstruction(u8),
    SingleRegisterParseError(u8),
    MemoryExceeded { size: usize, max: usize },
    Cartridge(CartridgeError),
}

impl Display for CpuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Error(msg) => write!(f, "Something went wrong: {msg}"),
            Self::UnknownInstruction(opcode) => write!(f, "Unknown opcode: {opcode:08b}"),
            Self::UnsupportedSingleRegister(register) => {
                write!(f, "Instruction does not support register {register:?}")
            }
            Self::SingleRegisterParseError(x) => {
                write!(f, "No single register matching {x:08b}")
            }
            Self::MemoryExceeded { size, max } => {
                write!(
                    f,
                    "Memory exceeded, actual size: {size:04X}, max: {max:04X}"
                )
            }
            Self::Cartridge(cartridge_error) => write!(f, "Cartridge error: {cartridge_error}"),
        }
    }
}

impl Error for CpuError {}

impl From<CartridgeError> for CpuError {
    fn from(value: CartridgeError) -> Self {
        Self::Cartridge(value)
    }
}
