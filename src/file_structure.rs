use binrw::binrw;

#[binrw]
#[brw(little)]
#[derive(Debug)]
pub struct RawHeader {
    pub file_size: u32,
    pub magic: u16,
    pub frames: u16,

    pub width: u16,
    pub height: u16,

    pub color_depth: u16,

    pub flags: u32,
    pub speed: u16,

    #[br(count = 8)]
    _reserved1: Vec<u8>,

    pub transparent_index: u8,

    #[br(count = 3)]
    _reserved2: Vec<u8>,

    pub color_count: u16,

    pub pixel_width: u8,
    pub pixel_height: u8,

    pub grid_x: i16,
    pub grid_y: i16,
    pub grid_width: u16,
    pub grid_height: u16,

    #[br(count = 84)]
    _future: Vec<u8>,
}
