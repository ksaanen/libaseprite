use binrw::BinRead;
use std::io::{Cursor, Read, Seek};
use crate::error_types::*;
use crate::data_model::*;
use crate::file_structure::*;

pub fn parse<R: Read + Seek>(
    mut reader: R,
) -> Result<AsepriteFile, ParseError> {
    let raw_header: RawHeader = RawHeader::read(&mut reader)?;

    if raw_header.magic != 0xA5E0 {
        return Err(ParseError::InvalidMagic);
    }

    let header = Header {
        file_size: raw_header.file_size,
        frames: raw_header.frames,
        width: raw_header.width,
        height: raw_header.height,
        color_depth: raw_header.color_depth,
    };

    let mut frames = Vec::new();

    for _ in 0..header.frames {
        frames.push(parse_frame(&mut reader)?);
    }

    Ok(AsepriteFile { header, frames })
}

fn parse_frame<R: Read + Seek>(
    reader: &mut R,
) -> Result<Frame, ParseError> {
    let frame_size = u32::read_le(reader)?;
    let magic = u16::read_le(reader)?;

    if magic != 0xF1FA {
        return Err(ParseError::InvalidMagic);
    }

    let old_chunk_count = u16::read_le(reader)?;
    let duration_ms = u16::read_le(reader)?;

    let _reserved = u16::read_le(reader)?;
    let new_chunk_count = u32::read_le(reader)?;

    let chunk_count = if new_chunk_count == 0 {
        old_chunk_count as u32
    } else {
        new_chunk_count
    };

    let mut chunks = Vec::new();

    for _ in 0..chunk_count {
        chunks.push(parse_chunk(reader)?);
    }

    let _ = frame_size;

    Ok(Frame {
        duration_ms,
        chunks,
    })
}

fn parse_chunk<R: Read + Seek>(
    reader: &mut R,
) -> Result<Chunk, ParseError> {
    let chunk_size = u32::read_le(reader)?;
    let chunk_type = u16::read_le(reader)?;

    let payload_size = chunk_size as usize - 6;

    let mut payload = vec![0u8; payload_size];
    reader.read_exact(&mut payload)?;

    let mut cursor = Cursor::new(payload);

    Ok(match chunk_type {
    0x2004 => Chunk::Layer(parse_layer_chunk(&mut cursor)?),
    0x2005 => Chunk::Cel(parse_cel_chunk(&mut cursor)?),
    0x2006 => Chunk::CelExtra(parse_cel_extra(&mut cursor)?),

    0x2008 => Chunk::ExternalFiles(
        parse_external_files(&mut cursor)?
    ),

    0x2019 => Chunk::Palette(
        parse_palette_chunk(&mut cursor)?
    ),

    0x2022 => Chunk::Slice(
        parse_slice_chunk(&mut cursor)?
    ),

    0x2023 => Chunk::Tileset(
        parse_tileset_chunk(&mut cursor)?
    ),

    0x0004 | 0x0011 => Chunk::OldPalette(
        parse_old_palette(
            &mut cursor,
            chunk_type,
        )?
    ),

    _ => Chunk::Unknown {
        chunk_type,
        data: cursor.into_inner(),
    },
})
}

fn parse_external_files<R: Read>(
    reader: &mut R,
) -> Result<ExternalFilesChunk, ParseError> {
    let count = u32::read_le(reader)?;

    let mut reserved = [0u8; 8];
    reader.read_exact(&mut reserved)?;

    let mut entries = Vec::new();

    for _ in 0..count {
        let id = u32::read_le(reader)?;

        let file_type = u8::read_le(reader)?;

        let mut reserved = [0u8; 7];
        reader.read_exact(&mut reserved)?;

        let path = read_string(reader)?;

        entries.push(ExternalFile {
            id,
            file_type,
            path,
        });
    }

    Ok(ExternalFilesChunk { entries })
}

fn parse_cel_chunk<R: Read>(
    reader: &mut R,
) -> Result<CelChunk, ParseError> {
    let layer_index = u16::read_le(reader)?;
    let x = i16::read_le(reader)?;
    let y = i16::read_le(reader)?;

    let opacity = u8::read_le(reader)?;
    let cel_type = u16::read_le(reader)?;

    let z_index = i16::read_le(reader)?;

    let mut reserved = [0u8; 5];
    reader.read_exact(&mut reserved)?;

    let content = match cel_type {
        0 => {
            let width = u16::read_le(reader)?;
            let height = u16::read_le(reader)?;

            let mut pixels = Vec::new();
            reader.read_to_end(&mut pixels)?;

            CelContent::Raw {
                width,
                height,
                pixels,
            }
        }

        1 => {
            let frame_position = u16::read_le(reader)?;

            CelContent::Linked {
                frame_position,
            }
        }

        2 => {
            let width = u16::read_le(reader)?;
            let height = u16::read_le(reader)?;

            let mut compressed = Vec::new();
            reader.read_to_end(&mut compressed)?;

            let mut decoder =
                flate2::read::ZlibDecoder::new(&compressed[..]);

            let mut pixels = Vec::new();
            decoder.read_to_end(&mut pixels)?;

            CelContent::Compressed {
                width,
                height,
                pixels,
            }
        }

        3 => {
            CelContent::Tilemap(
                parse_tilemap_cel(reader)?
            )
        }

        _ => CelContent::Linked {
            frame_position: 0,
        },
    };

    Ok(CelChunk {
        layer_index,
        x,
        y,
        opacity,
        cel_type,
        z_index,
        content,
    })
}

fn parse_cel_extra<R: Read>(
    reader: &mut R,
) -> Result<CelExtraChunk, ParseError> {
    let flags = u32::read_le(reader)?;

    let precise_x = i32::read_le(reader)? as f64 / 65536.0;
    let precise_y = i32::read_le(reader)? as f64 / 65536.0;

    let width = u32::read_le(reader)? as f64 / 65536.0;
    let height = u32::read_le(reader)? as f64 / 65536.0;

    let mut reserved = [0u8; 16];
    reader.read_exact(&mut reserved)?;

    Ok(CelExtraChunk {
        flags,
        precise_x,
        precise_y,
        width,
        height,
    })
}

fn parse_tags_chunk<R: Read>(
    reader: &mut R,
) -> Result<TagsChunk, ParseError> {
    let count = u16::read_le(reader)?;

    let mut reserved = [0u8; 8];
    reader.read_exact(&mut reserved)?;

    let mut tags = Vec::new();

    for _ in 0..count {
        let from_frame = u16::read_le(reader)?;
        let to_frame = u16::read_le(reader)?;
        let direction = u8::read_le(reader)?;

        let mut skip = [0u8; 8];
        reader.read_exact(&mut skip)?;

        let name = read_string(reader)?;

        tags.push(Tag {
            from_frame,
            to_frame,
            direction,
            name,
        });
    }

    Ok(TagsChunk { tags })
}

fn parse_slice_chunk<R: Read>(
    reader: &mut R,
) -> Result<SliceChunk, ParseError> {
    let key_count = u32::read_le(reader)?;
    let flags = u32::read_le(reader)?;

    let _reserved = u32::read_le(reader)?;

    let name = read_string(reader)?;

    let mut keys = Vec::new();

    for _ in 0..key_count {
        let frame = u32::read_le(reader)?;

        let x = i32::read_le(reader)?;
        let y = i32::read_le(reader)?;

        let width = u32::read_le(reader)?;
        let height = u32::read_le(reader)?;

        let center = if flags & 0x1 != 0 {
            Some(SliceCenter {
                x: i32::read_le(reader)?,
                y: i32::read_le(reader)?,
                width: u32::read_le(reader)?,
                height: u32::read_le(reader)?,
            })
        } else {
            None
        };

        let pivot = if flags & 0x2 != 0 {
            Some(SlicePivot {
                x: i32::read_le(reader)?,
                y: i32::read_le(reader)?,
            })
        } else {
            None
        };

        keys.push(SliceKey {
            frame,
            x,
            y,
            width,
            height,
            center,
            pivot,
        });
    }

    Ok(SliceChunk {
        name,
        flags,
        keys,
    })
}


fn parse_user_data<R: Read>(
    reader: &mut R,
) -> Result<UserDataChunk, ParseError> {
    let flags = u32::read_le(reader)?;

    let text = if flags & 1 != 0 {
        Some(read_string(reader)?)
    } else {
        None
    };

    let color = if flags & 2 != 0 {
        let r = u8::read_le(reader)?;
        let g = u8::read_le(reader)?;
        let b = u8::read_le(reader)?;
        let a = u8::read_le(reader)?;

        Some([r, g, b, a])
    } else {
        None
    };

    Ok(UserDataChunk {
        flags,
        text,
        color,
    })
}

fn parse_color_profile<R: Read>(
    reader: &mut R,
) -> Result<ColorProfileChunk, ParseError> {
    let profile_type = u16::read_le(reader)?;
    let flags = u16::read_le(reader)?;

    let fixed_gamma = u32::read_le(reader)?;

    let gamma = fixed_gamma as f32 / 65536.0;

    let mut reserved = [0u8; 8];
    reader.read_exact(&mut reserved)?;

    let icc_profile = if profile_type == 2 {
        let len = u32::read_le(reader)? as usize;

        let mut data = vec![0; len];
        reader.read_exact(&mut data)?;

        Some(data)
    } else {
        None
    };

    Ok(ColorProfileChunk {
        profile_type,
        flags,
        gamma,
        icc_profile,
    })
}

fn parse_palette_chunk<R: Read>(
    reader: &mut R,
) -> Result<PaletteChunk, ParseError> {
    let palette_size = u32::read_le(reader)?;
    let first_index = u32::read_le(reader)?;
    let last_index = u32::read_le(reader)?;

    let mut reserved = [0u8; 8];
    reader.read_exact(&mut reserved)?;

    let mut entries = Vec::new();

    for _ in first_index..=last_index {
        let flags = u16::read_le(reader)?;

        let r = u8::read_le(reader)?;
        let g = u8::read_le(reader)?;
        let b = u8::read_le(reader)?;
        let a = u8::read_le(reader)?;

        let name = if flags & 1 != 0 {
            Some(read_string(reader)?)
        } else {
            None
        };

        entries.push(PaletteEntry {
            flags,
            rgba: [r, g, b, a],
            name,
        });
    }

    Ok(PaletteChunk {
        palette_size,
        first_index,
        last_index,
        entries,
    })
}


fn parse_layer_chunk<R: Read>(
    reader: &mut R,
) -> Result<LayerChunk, ParseError> {
    let flags = u16::read_le(reader)?;
    let layer_type = u16::read_le(reader)?;
    let child_level = u16::read_le(reader)?;

    let _default_width = u16::read_le(reader)?;
    let _default_height = u16::read_le(reader)?;

    let blend_mode = u16::read_le(reader)?;
    let opacity = u8::read_le(reader)?;

    let mut reserved = [0u8; 3];
    reader.read_exact(&mut reserved)?;

    let name = read_string(reader)?;

    Ok(LayerChunk {
        flags,
        layer_type,
        child_level,
        blend_mode,
        opacity,
        name,
    })
}

fn read_string<R: Read>(reader: &mut R) -> Result<String, ParseError> {
    let len = u16::read_le(reader)? as usize;

    let mut buf = vec![0; len];
    reader.read_exact(&mut buf)?;

    Ok(String::from_utf8_lossy(&buf).into_owned())
}

fn parse_tileset_chunk<R: Read>(
    reader: &mut R,
) -> Result<TilesetChunk, ParseError> {
    let id = u32::read_le(reader)?;

    let flags = u32::read_le(reader)?;

    let tile_count = u32::read_le(reader)?;

    let tile_width = u16::read_le(reader)?;
    let tile_height = u16::read_le(reader)?;

    let base_index = i16::read_le(reader)?;

    let mut reserved = [0u8; 14];
    reader.read_exact(&mut reserved)?;

    let name = read_string(reader)?;

    let external_file_id =
        if flags & 0x1 != 0 {
            Some(u32::read_le(reader)?)
        } else {
            None
        };

    let compressed_tiles =
        if flags & 0x2 != 0 {
            let data_len = u32::read_le(reader)? as usize;

            let mut data = vec![0; data_len];
            reader.read_exact(&mut data)?;

            Some(data)
        } else {
            None
        };

    Ok(TilesetChunk {
        id,
        flags,
        tile_count,
        tile_width,
        tile_height,
        base_index,
        name,
        external_file_id,
        compressed_tiles,
    })
}

fn parse_old_palette<R: Read>(
    reader: &mut R,
    chunk_type: u16,
) -> Result<OldPaletteChunk, ParseError> {
    let packet_count = u16::read_le(reader)?;

    let mut packets = Vec::new();

    for _ in 0..packet_count {
        let skip_entries = u8::read_le(reader)?;
        let color_count_raw = u8::read_le(reader)?;

        let color_count =
            if color_count_raw == 0 {
                256
            } else {
                color_count_raw as usize
            };

        let mut colors = Vec::new();

        for _ in 0..color_count {
            let mut r = u8::read_le(reader)?;
            let mut g = u8::read_le(reader)?;
            let mut b = u8::read_le(reader)?;

            if chunk_type == 0x0004 {
                r *= 4;
                g *= 4;
                b *= 4;
            }

            colors.push([r, g, b, 255]);
        }

        packets.push(OldPalettePacket {
            skip_entries,
            colors,
        });
    }

    Ok(OldPaletteChunk { packets })
}

fn parse_tilemap_cel<R: Read>(
    reader: &mut R,
) -> Result<TilemapCel, ParseError> {
    let width = u16::read_le(reader)?;
    let height = u16::read_le(reader)?;

    let bits_per_tile = u16::read_le(reader)?;

    let id_mask = u32::read_le(reader)?;
    let xflip_mask = u32::read_le(reader)?;
    let yflip_mask = u32::read_le(reader)?;
    let rotation_mask = u32::read_le(reader)?;

    let mut reserved = [0u8; 10];
    reader.read_exact(&mut reserved)?;

    let mut compressed = Vec::new();
    reader.read_to_end(&mut compressed)?;

    let mut decoder =
        flate2::read::ZlibDecoder::new(&compressed[..]);

    let mut raw = Vec::new();
    decoder.read_to_end(&mut raw)?;

    let tile_count = width as usize * height as usize;

    let mut cursor = Cursor::new(raw);

    let mut tiles = Vec::with_capacity(tile_count);

    for _ in 0..tile_count {
        let value = u32::read_le(&mut cursor)?;

        tiles.push(Tile {
            tile_id: value & id_mask,
            x_flip: value & xflip_mask != 0,
            y_flip: value & yflip_mask != 0,
            rotate_90: value & rotation_mask != 0,
        });
    }

    Ok(TilemapCel {
        width,
        height,
        bits_per_tile,
        id_mask,
        xflip_mask,
        yflip_mask,
        rotation_mask,
        tiles,
    })
}
