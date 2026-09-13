use std::str::FromStr;

use capstone::{Capstone, Endian, NO_EXTRA_MODE};
use hexpatch_keystone::Keystone;

use crate::error::UnknownArchError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    X86_16,
    X86,
    X64,
    Arm,
    Arm64,
    Ppc32,
    Ppc64,
    Mips32,
    Mips64,
    Thumb,
    Riscv32,
    Riscv64,
}

impl FromStr for Arch {
    type Err = UnknownArchError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "x86_16" | "x86-16" => Self::X86_16,
            "x86" | "x86_32" | "x86-32" => Self::X86,
            "x64" | "x86_64" | "x86-64" => Self::X64,
            "arm" => Self::Arm,
            "arm64" | "aarch64" => Self::Arm64,
            "ppc" | "ppc32" => Self::Ppc32,
            "ppc64" => Self::Ppc64,
            "mips" | "mips32" => Self::Mips32,
            "mips64" => Self::Mips64,
            "thumb" => Self::Thumb,
            "riscv" | "riscv32" => Self::Riscv32,
            "riscv64" => Self::Riscv64,
            _ => return Err(UnknownArchError),
        })
    }
}

impl Arch {
    pub fn capstone(self) -> Capstone {
        use capstone::{Arch, Mode};
        let (arch, mode, endian) = match self {
            Self::X86_16 => (Arch::X86, Mode::Mode16, None),
            Self::X86 => (Arch::X86, Mode::Mode32, None),
            Self::X64 => (Arch::X86, Mode::Mode64, None),
            Self::Arm => (Arch::ARM, Mode::Arm, None),
            Self::Arm64 => (Arch::ARM64, Mode::Arm, None),
            Self::Ppc32 => (Arch::PPC, Mode::Mode32, Some(Endian::Big)),
            Self::Ppc64 => (Arch::PPC, Mode::Mode64, Some(Endian::Big)),
            Self::Mips32 => (Arch::MIPS, Mode::Mips32, Some(Endian::Big)),
            Self::Mips64 => (Arch::MIPS, Mode::Mips64, Some(Endian::Big)),
            Self::Thumb => (Arch::ARM, Mode::Thumb, None),
            Self::Riscv32 => (Arch::RISCV, Mode::RiscV32, None),
            Self::Riscv64 => (Arch::RISCV, Mode::RiscV64, None),
        };
        Capstone::new_raw(arch, mode, NO_EXTRA_MODE, endian).unwrap()
    }

    pub fn keystone(self) -> Keystone {
        use hexpatch_keystone::{Arch, Mode};
        let (arch, mode) = match self {
            Self::X86_16 => (Arch::X86, Mode::MODE_16),
            Self::X86 => (Arch::X86, Mode::MODE_32),
            Self::X64 => (Arch::X86, Mode::MODE_64),
            Self::Arm => (Arch::ARM, Mode::ARM),
            Self::Arm64 => (Arch::ARM64, Mode::LITTLE_ENDIAN),
            Self::Ppc32 => (Arch::PPC, Mode::PPC32 | Mode::BIG_ENDIAN),
            Self::Ppc64 => (Arch::PPC, Mode::PPC64 | Mode::BIG_ENDIAN),
            Self::Mips32 => (Arch::MIPS, Mode::MIPS32 | Mode::BIG_ENDIAN),
            Self::Mips64 => (Arch::MIPS, Mode::MIPS64 | Mode::BIG_ENDIAN),
            Self::Thumb => (Arch::ARM, Mode::THUMB),
            Self::Riscv32 => (Arch::RISCV, Mode::RISCV32),
            Self::Riscv64 => (Arch::RISCV, Mode::RISCV64),
        };
        Keystone::new(arch, mode).unwrap()
    }

    pub fn highlight_lang(self) -> &'static str {
        match self {
            Self::X86_16 | Self::X86 | Self::X64 => "x86asm",
            Self::Arm | Self::Arm64 | Self::Ppc32 | Self::Ppc64 | Self::Thumb => "armasm",
            Self::Mips32 | Self::Mips64 => "mipsasm",
            Self::Riscv32 | Self::Riscv64 => "riscvasm",
        }
    }
}
