use rsmpeg_macros::IntoStr;

#[derive(Debug, Clone, PartialEq, IntoStr)]
#[into_str_ncc = 4]
pub enum BoxType {
    /// File Type Box
    ///
    /// Identifies the file type and compatible brands (e.g., isom, mp42, heic).
    FTYP,
    /// Movie Box
    ///
    /// Contains track definitions, timing, and codec info.
    MOOV,
    /// Media Data Box
    ///
    /// Contains the actual media data.
    MDAT,
    /// Track Box
    ///
    /// Contains media information for a single track.
    /// Contains:
    /// - TKHD (Track Header)
    /// - MDIA (Media)
    TRAK,
    /// Track Header Box
    ///
    /// Contains track-specific information Track ID, duration, dimensions (for video).
    TKHD,
    /// Media Box
    ///
    /// Describes the media type and timing.
    ///
    /// Contains:
    /// - MDHD (Media Header)
    /// - HDLR (Handler Reference)
    /// - MINF (Media Information)
    MDIA,
    /// Media Header Box
    ///
    /// Contains overall information about the media (e.g., duration, language).
    MDHD,
    /// Handler Reference Box
    ///
    /// Declares the type of media (vide, soun, pict, subt).
    HDLR,
    /// Media Information Box
    ///
    /// Contains media-specific information.
    ///
    /// Contains:
    /// - VMHD/SMHD (Video/Sound Media Header)
    /// - NMHD (Null Media Header)
    /// - STBL (Sample Table)
    MINF,
    /// Video Media Header Box
    ///
    /// Contains Video-specific flags (rarely used now).
    VMHD,
    /// Sound Media Header Box
    ///
    /// Contains Sound-specific information.
    SMHD,
    /// Null Media Header Box
    ///
    /// For non-audio/video tracks (e.g., metadata).
    NMHD,
    /// Sample Table Box
    ///
    /// The most important part: maps samples to mdat
    ///
    /// Contains:
    /// - STSD (Sample Descriptions - codec info)
    /// - STTS (Decoding Time to Sample - timing info)
    /// - CTTS (Composition Time to Sample - PTS info)
    /// - STSC (Sample To Chunk - chunk info)
    /// - STSZ (Sample Size - size info)
    /// - STCO (Chunk Offset - offset info)
    /// - CO64 (Chunk Offset 64-bit - offset info)
    /// - STSS (Sync Sample - keyframe info)
    STBL,
    /// Sample Descriptions Box
    ///
    /// Codec information (e.g., H.264 SPS/PPS, AAC config, HEVC VPS/SPS/PPS).
    ///
    /// Defines how to interpret the raw bytes in mdat.
    STSD,
    /// Decoding Time to Sample Box
    ///
    /// - Timing: how long each sample lasts.
    STTS,
    /// Composition Time to Sample Box
    ///
    /// - For video with B-frames: maps decode order to presentation order.
    CTTS,
    /// Sample To Chunk Box
    ///
    /// - Groups samples into chunks.
    STSC,
    /// Sample Size Box
    ///
    /// - Size of each sample.
    STSZ,
    /// Chunk Offset Box
    ///
    /// - File offsets into mdat where chunks start.
    STCO,
    /// Chunk Offset 64-bit Box
    ///
    /// - File offsets into mdat where chunks start (64-bit).
    CO64,
    /// Sync Sample Box
    ///
    /// - Indicates sync samples (keyframes) in the stream.
    STSS,
    /// Visual Sample Entry: H.264/AVC ('avc1')
    ///
    /// Sample entry inside STSD.
    /// Declares the codec and references the AVC decoder configuration box:
    /// - avcC (AVC Decoder Configuration) → carries SPS/PPS.
    AVC1,
    /// Visual Sample Entry: HEVC ('hvc1')
    ///
    /// Sample entry inside STSD.
    /// Declares the codec and references the HEVC decoder configuration box:
    /// - hvcC (HEVC Decoder Configuration) → carries VPS/SPS/PPS.
    HVC1,
    /// Visual Sample Entry: HEVC ('hev1')
    ///
    /// Sample entry inside STSD (parameter sets may be in-band).
    /// Declares the codec and may reference the HEVC decoder configuration box:
    /// - hvcC (HEVC Decoder Configuration) → carries VPS/SPS/PPS.
    HEV1,
    /// Visual Sample Entry: VP9 ('vp09')
    ///
    /// Sample entry inside STSD.
    /// Declares the codec and references the VP decoder configuration box:
    /// - vpcC (VP Codec Configuration) → VP9 config.
    VP09,
    /// AVC Decoder Configuration Box ('avcC')
    ///
    /// Carries SPS/PPS for H.264/AVC.
    AVCC,
    /// HEVC Decoder Configuration Box ('hvcC')
    ///
    /// Carries VPS/SPS/PPS for HEVC.
    HVCC,
    /// VP Codec Configuration Box ('vpcC')
    ///
    /// Carries VP9 decoder configuration.
    VPCC,
    /// AV1 Codec Configuration Box ('av1C')
    ///
    /// Carries AV1 decoder configuration (OBU config).
    AV1C,
    /// Pixel Aspect Ratio Box ('pasp')
    ///
    /// Optional; defines pixel aspect ratio (hSpacing/vSpacing).
    PASP,
    /// Colour Information Box ('colr')
    ///
    /// Colour primaries, transfer function, and matrix coefficients.
    COLR,
    /// Clean Aperture Box ('clap')
    ///
    /// Clean aperture (cropping) information.
    CLAP,
    /// Audio Sample Entry: MPEG-4/AAC ('mp4a')
    ///
    /// Sample entry inside STSD.
    /// Declares AAC or other MPEG-4 audio codec.
    /// Contains:
    /// - ESDS (Elementary Stream Descriptor Box) → codec config (AAC profile, sampling rate, channels).
    MP4A,

    /// Audio Sample Entry: Dolby Digital ('ac-3')
    ///
    /// Sample entry inside STSD.
    #[allow(non_camel_case_types)]
    AC_3,

    /// Audio Sample Entry: Enhanced AC-3 ('ec-3')
    ///
    /// Sample entry inside STSD.
    #[allow(non_camel_case_types)]
    EC_3,

    /// Audio Sample Entry: Opus ('Opus')
    ///
    /// Sample entry inside STSD.
    OPUS,
    /// Meta Box ('meta')
    ///
    /// Container for image metadata.
    /// Contains:
    /// - HDLR (Handler Reference)
    /// - IINF (Item Info Box)
    /// - ILOC (Item Location Box)
    /// - IPRP (Item Properties Box)
    /// - PITM (Primary Item Box)
    META,

    /// Item Info Box ('iinf')
    ///
    /// Lists items (images, thumbnails, metadata).
    IINF,

    /// Item Location Box ('iloc')
    ///
    /// Describes where each item's data is stored (mdat or inline).
    ILOC,

    /// Item Properties Box ('iprp')
    ///
    /// Properties of items (resolution, codec, color, etc.).
    IPRP,

    /// Primary Item Box ('pitm')
    ///
    /// Declares the primary (main) image item.
    PITM,

    /// Image Sample Entry: AV1 ('av01')
    ///
    /// AV1-encoded image.
    /// References:
    /// - AV1C (AV1 Codec Configuration)
    AV01,

    /// Image Sample Entry: JPEG ('jpeg')
    ///
    /// JPEG-encoded image.
    JPEG,
    /// UUID Box
    ///
    /// Contains a user-defined UUID.
    UUID,
}
