use std::fmt::Debug;

pub mod boxheader;
pub mod boxtypes;
pub mod ftyp;
pub mod moov;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Fourcc(pub [u8; 4]);

impl Fourcc {
    pub const fn from_bytes(b: [u8; 4]) -> Self {
        Self(b)
    }
    pub const fn as_bytes(&self) -> &[u8; 4] {
        &self.0
    }
    pub fn as_str_lossy(&self) -> String {
        if self.0.iter().all(|&c| (0x20..=0x7E).contains(&c)) {
            String::from_utf8_lossy(&self.0).into_owned()
        } else {
            format!("0x{:02X?}", self.0)
        }
    }
}

impl Debug for Fourcc {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Fourcc({:?})", self.as_str_lossy())
    }
}

// Optional: enum for well-known brands, purely for ergonomics
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnownBrand {
    Isom,
    Iso6,
    Mp41,
    Mp42,
    Avif,
    Heic,
    Heix,
    Mif1,
    Msf1, // etc.
}

impl KnownBrand {
    pub fn fourcc(self) -> Fourcc {
        use KnownBrand::*;
        match self {
            Isom => Fourcc(*b"isom"),
            Iso6 => Fourcc(*b"iso6"),
            Mp41 => Fourcc(*b"mp41"),
            Mp42 => Fourcc(*b"mp42"),
            Avif => Fourcc(*b"avif"),
            Heic => Fourcc(*b"heic"),
            Heix => Fourcc(*b"heix"),
            Mif1 => Fourcc(*b"mif1"),
            Msf1 => Fourcc(*b"msf1"),
        }
    }
}
