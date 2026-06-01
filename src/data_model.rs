use std::io::{Cursor, Read, Seek};

#[derive(Debug)]
pub struct AsepriteFile {
    pub header: Header,
    pub frames: Vec<Frame>,
}

#[derive(Debug)]
pub struct Frame {
    pub duration_ms: u16,
    pub chunks: Vec<Chunk>,
}

#[derive(Debug)]
pub enum Chunk {
    Layer(LayerChunk),
    Cel(CelChunk),
    CelExtra(CelExtraChunk),
    Palette(PaletteChunk),

    OldPalette(OldPaletteChunk),

    Tags(TagsChunk),
    ColorProfile(ColorProfileChunk),
    UserData(UserDataChunk),

    Slice(SliceChunk),
    Tileset(TilesetChunk),
    ExternalFiles(ExternalFilesChunk),

    Unknown {
        chunk_type: u16,
        data: Vec<u8>,
    },
}

#[derive(Debug)]
pub struct LayerChunk {
    pub flags: u16,
    pub layer_type: u16,
    pub child_level: u16,
    pub blend_mode: u16,
    pub opacity: u8,
    pub name: String,
}

#[derive(Debug)]
pub struct CelChunk {
    pub layer_index: u16,
    pub x: i16,
    pub y: i16,
    pub opacity: u8,
    pub cel_type: u16,
    pub z_index: i16,

    pub content: CelContent,
}

#[derive(Debug)]
pub struct CelExtraChunk {
    pub flags: u32,

    pub precise_x: f64,
    pub precise_y: f64,

    pub width: f64,
    pub height: f64,
}

#[derive(Debug)]
pub struct ExternalFilesChunk {
    pub entries: Vec<ExternalFile>,
}

#[derive(Debug)]
pub struct ExternalFile {
    pub id: u32,
    pub file_type: u8,
    pub path: String,
}

#[derive(Debug)]
pub enum CelContent {
    Raw {
        width: u16,
        height: u16,
        pixels: Vec<u8>,
    },

    Compressed {
        width: u16,
        height: u16,
        pixels: Vec<u8>,
    },

    Linked {
        frame_position: u16,
    },

    Tilemap(TilemapCel),
}

#[derive(Debug)]
pub struct OldPaletteChunk {
    pub packets: Vec<OldPalettePacket>,
}

#[derive(Debug)]
pub struct OldPalettePacket {
    pub skip_entries: u8,
    pub colors: Vec<[u8;4]>,
}

#[derive(Debug)]
pub struct PaletteChunk {
    pub palette_size: u32,
    pub first_index: u32,
    pub last_index: u32,
    pub entries: Vec<PaletteEntry>,
}

#[derive(Debug)]
pub struct PaletteEntry {
    pub flags: u16,
    pub rgba: [u8; 4],
    pub name: Option<String>,
}

#[derive(Debug)]
pub struct TagsChunk {
    pub tags: Vec<Tag>,
}

#[derive(Debug)]
pub struct Tag {
    pub from_frame: u16,
    pub to_frame: u16,
    pub direction: u8,
    pub name: String,
}

#[derive(Debug)]
pub struct ColorProfileChunk {
    pub profile_type: u16,
    pub flags: u16,
    pub gamma: f32,
    pub icc_profile: Option<Vec<u8>>,
}

#[derive(Debug)]
pub struct UserDataChunk {
    pub flags: u32,
    pub text: Option<String>,
    pub color: Option<[u8; 4]>,
}

#[derive(Debug)]
pub struct Header {
    pub file_size: u32,
    pub frames: u16,
    pub width: u16,
    pub height: u16,
    pub color_depth: u16,
}

#[derive(Debug)]
pub struct SliceChunk {
    pub name: String,
    pub flags: u32,
    pub keys: Vec<SliceKey>,
}

#[derive(Debug)]
pub struct SliceKey {
    pub frame: u32,

    pub x: i32,
    pub y: i32,

    pub width: u32,
    pub height: u32,

    pub center: Option<SliceCenter>,
    pub pivot: Option<SlicePivot>,
}

#[derive(Debug)]
pub struct SliceCenter {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug)]
pub struct SlicePivot {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug)]
pub struct TilesetChunk {
    pub id: u32,
    pub flags: u32,

    pub tile_count: u32,

    pub tile_width: u16,
    pub tile_height: u16,

    pub base_index: i16,

    pub name: String,

    pub external_file_id: Option<u32>,

    pub compressed_tiles: Option<Vec<u8>>,
}

#[derive(Debug)]
pub struct TilemapCel {
    pub width: u16,
    pub height: u16,

    pub bits_per_tile: u16,

    pub id_mask: u32,
    pub xflip_mask: u32,
    pub yflip_mask: u32,
    pub rotation_mask: u32,

    pub tiles: Vec<Tile>,
}

#[derive(Debug)]
pub struct Tile {
    pub tile_id: u32,
    pub x_flip: bool,
    pub y_flip: bool,
    pub rotate_90: bool,
}
