use std::path::Path;
use rsmpeg_macros::IntoStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, IntoStr)]
pub enum Mime {
    MP4,
    MKV,
}

impl Mime {
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?;
        Mime::from_str_ignore_case(ext)
    }
}