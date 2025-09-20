use super::Fourcc;
use super::boxheader::BoxHeader;

#[derive(Debug)]
pub struct FtypBox {
    pub major_brand: Fourcc,
    pub minor_version: u32,
    pub compatible_brands: Vec<Fourcc>,
}

impl FtypBox {
    pub fn read<R: std::io::Read>(reader: &mut R, header: &BoxHeader) -> std::io::Result<Self> {
        let mut major_brand = [0; 4];
        reader.read_exact(&mut major_brand)?;
        let major_brand = Fourcc::from_bytes(major_brand);
        let mut minor_version = [0; 4];
        reader.read_exact(&mut minor_version)?;
        let minor_version = u32::from_be_bytes(minor_version);
        let mut compatible_brands = Vec::new();
        let mut bytes_read = 8;
        while bytes_read < header.remaining_size {
            let mut brand = [0; 4];
            reader.read_exact(&mut brand)?;
            compatible_brands.push(Fourcc::from_bytes(brand));
            bytes_read += 4;
        }
        Ok(FtypBox {
            major_brand,
            minor_version,
            compatible_brands,
        })
    }

    pub fn has_brand(&self, brand: Fourcc) -> bool {
        self.major_brand == brand || self.compatible_brands.iter().any(|&b| b == brand)
    }
}
