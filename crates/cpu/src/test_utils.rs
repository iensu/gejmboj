//! Shared helpers for unit tests within this crate.

use crate::bus::Bus;
use crate::cpu::CpuFlags;
use crate::registers::Registers;

/// Returns a fresh set of registers, memory, and CPU flags for use in tests.
pub fn setup() -> (Registers, Bus, CpuFlags) {
    let mut r = Registers::new();
    let mut b = Bus::new_no_mbc();
    let c = CpuFlags::new();

    r.reset();

    // Clear flags for simpler testing
    r.set_flags(0);

    b.reset();

    (r, b, c)
}
