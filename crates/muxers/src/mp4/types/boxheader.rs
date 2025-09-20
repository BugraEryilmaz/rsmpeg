pub use super::boxtypes::BoxType;
use std::io::{self, Read};

pub struct BoxHeader {
    pub remaining_size: u64,
    pub typ: BoxType,
    pub user_type: Option<[u8; 16]>,
}

impl BoxHeader {
    pub fn read<R: Read>(reader: &mut R) -> io::Result<Self> {
        let mut size_buf = [0u8; 4];
        reader.read_exact(&mut size_buf)?;
        let size = u32::from_be_bytes(size_buf) as u64;

        let mut type_buf = [0u8; 4];
        reader.read_exact(&mut type_buf)?;
        let typ = BoxType::from_4cc(&type_buf)
            .ok_or(io::Error::from(io::ErrorKind::InvalidData))?;

        let mut remaining_size = if size == 1 {
            let mut largesize_buf = [0u8; 8];
            reader.read_exact(&mut largesize_buf)?;
            let size = u64::from_be_bytes(largesize_buf);
            size - 16
        } else {
            size - 8
        };

        let user_type = if typ == BoxType::UUID {
            let mut user_type_buf = [0u8; 16];
            reader.read_exact(&mut user_type_buf)?;
            remaining_size -= 16;
            Some(user_type_buf)
        } else {
            None
        };

        Ok(BoxHeader {
            remaining_size,
            typ,
            user_type,
        })
    }
}
