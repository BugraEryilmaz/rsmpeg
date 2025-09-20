pub struct Files {
    pub file: Vec<Container>,
}

pub struct Container {
    pub metadata: ContainerMetadata,
    pub typ: ContainerType,
    pub streams: Vec<Stream>,
}

pub struct ContainerMetadata {
    pub title: String,
    pub author: String,
    pub duration: u32,
}

pub enum ContainerType {
    Mp4,
    Mkv,
}

pub struct Stream {
    pub id: u32,
    pub media_type: MediaType, // Video, Audio, Subtitle, Image
    pub codec: Codec,
    pub codec_params: CodecParams,
    pub timescale: u32,
    pub duration: u64,
    pub samples: Vec<Sample>,
}

pub enum MediaType {
    Video,
    Audio,
    Subtitle,
    Image,
}

pub enum Codec {
    H264,
    H265,
    AAC,
    MP3,
}

pub struct CodecParams {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub channels: Option<u16>,
    pub sample_rate: Option<u32>,
    pub extradata: Option<Vec<u8>>, // SPS/PPS, AudioSpecificConfig, etc.
}

pub struct Sample {
    pub size: u32,
    pub offset: u64, // seek position in file
    pub dts: u64,
    pub pts: u64,
    pub is_keyframe: bool,
}
