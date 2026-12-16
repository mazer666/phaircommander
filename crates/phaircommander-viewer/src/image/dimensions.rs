// SPDX-License-Identifier: AGPL-3.0-or-later
//! The size of an image in pixels.
//!
//! WHAT: the dimensions of a picture ([`ImageDimensions`]) and the reading of
//!       them from the head of the file ([`ImageDimensions::of`]).
//! WHY: the viewer shows the size of the picture next to the picture, and a
//!       wrong size is worse than no size — the user scales the window by
//!       it. The size therefore comes from the file itself and never from the
//!       name of the file (FR-53).
//! EXAMPLE:
//! ```no_run
//! use phaircommander_viewer::image::ImageDimensions;
//! use phaircommander_viewer::image::ImageFormat;
//!
//! let dimensions = ImageDimensions::of(ImageFormat::Png, b"not an image");
//! assert_eq!(dimensions, None);
//! ```

use super::ImageFormat;

/// The size of an image in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageDimensions {
    /// The width of the picture in pixels.
    pub width: u32,

    /// The height of the picture in pixels.
    pub height: u32,
}

impl ImageDimensions {
    /// Reads the size of the picture of the given format.
    ///
    /// WHY: every format keeps its size in its own place — the PNG in the
    ///       head of the file, the JPEG in a marker in the middle of it, the
    ///       TIFF in a list of tags. The reader therefore needs to know the
    ///       format before it looks at the bytes.
    pub fn of(format: ImageFormat, bytes: &[u8]) -> Option<ImageDimensions> {
        match format {
            ImageFormat::Png => png(bytes),
            ImageFormat::Jpeg => jpeg(bytes),
            ImageFormat::Gif => gif(bytes),
            ImageFormat::Bmp => bmp(bytes),
            ImageFormat::WebP => webp(bytes),
            ImageFormat::Tiff => tiff(bytes),
        }
    }
}

/// The PNG keeps the size in the first block after the sign.
fn png(bytes: &[u8]) -> Option<ImageDimensions> {
    // WHY: the sign is eight bytes, the length of the block four and the
    //       name of the block four — the size follows at byte sixteen.
    if bytes.len() < 24 || &bytes[12..16] != b"IHDR" {
        return None;
    }
    Some(ImageDimensions {
        width: be_u32(bytes, 16)?,
        height: be_u32(bytes, 20)?,
    })
}

/// The GIF keeps the size in its head, in two bytes each.
fn gif(bytes: &[u8]) -> Option<ImageDimensions> {
    if bytes.len() < 10 {
        return None;
    }
    Some(ImageDimensions {
        width: le_u16(bytes, 6)? as u32,
        height: le_u16(bytes, 8)? as u32,
    })
}

/// The Windows bitmap keeps the size in its head, but in two different shapes.
fn bmp(bytes: &[u8]) -> Option<ImageDimensions> {
    // WHY: the header of the bitmap says how long it is. The old core
    //       header (12 bytes) counts with 16 bits, the newer info header
    //       (40 bytes) with 32 bits.
    if bytes.len() < 18 {
        return None;
    }
    let laenge = le_u32(bytes, 14)?;
    if laenge == 12 {
        if bytes.len() < 22 {
            return None;
        }
        return Some(ImageDimensions {
            width: le_u16(bytes, 18)? as u32,
            height: le_u16(bytes, 20)? as u32,
        });
    }
    if bytes.len() < 26 {
        return None;
    }
    Some(ImageDimensions {
        // WHY: the height of the info header may be negative — the picture
        //       then stands on its head.
        width: le_i32(bytes, 18)?.unsigned_abs(),
        height: le_i32(bytes, 22)?.unsigned_abs(),
    })
}

/// The JPEG keeps the size in a marker that may lie anywhere in the head.
fn jpeg(bytes: &[u8]) -> Option<ImageDimensions> {
    let mut at = 2usize;
    while at + 4 <= bytes.len() {
        if bytes[at] != 0xFF {
            return None;
        }
        let marker = bytes[at + 1];
        // WHY: some markers stand alone and carry no length.
        if marker == 0x01 || marker == 0xD8 || marker == 0xD9 || (0xD0..=0xD7).contains(&marker) {
            at += 2;
            continue;
        }
        let laenge = be_u16(bytes, at + 2)? as usize;
        if laenge < 2 {
            return None;
        }
        // WHY: the markers of the frame are the ones with the size — the
        //       others (the quantisation, the tables of the huffman code)
        //       carry no size.
        let ist_rahmen = matches!(
            marker,
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
        );
        if ist_rahmen {
            if bytes.len() < at + 9 {
                return None;
            }
            return Some(ImageDimensions {
                height: be_u16(bytes, at + 5)? as u32,
                width: be_u16(bytes, at + 7)? as u32,
            });
        }
        at += 2 + laenge;
    }
    None
}

/// The WebP keeps the size in its first block, and the block says which
/// kind of picture it is.
fn webp(bytes: &[u8]) -> Option<ImageDimensions> {
    if bytes.len() < 30 {
        return None;
    }
    match &bytes[12..16] {
        // WHY: the extended format carries the size of the canvas as a
        //       three byte number that counts from zero.
        b"VP8X" => Some(ImageDimensions {
            width: le_u24(bytes, 24)? + 1,
            height: le_u24(bytes, 27)? + 1,
        }),
        // WHY: the lossy format carries the size in the head of the frame,
        //       in fourteen bits each.
        b"VP8 " => Some(ImageDimensions {
            width: le_u16(bytes, 26)? as u32 & 0x3FFF,
            height: le_u16(bytes, 28)? as u32 & 0x3FFF,
        }),
        // WHY: the lossless format packs both sizes into one word of
        //       thirty-two bits, fourteen bits each.
        b"VP8L" => {
            let beide = le_u32(bytes, 21)?;
            Some(ImageDimensions {
                width: (beide & 0x3FFF) + 1,
                height: ((beide >> 14) & 0x3FFF) + 1,
            })
        }
        _ => None,
    }
}

/// The TIFF keeps the size in a list of tags, and the list may stand in
/// either of the two byte orders.
fn tiff(bytes: &[u8]) -> Option<ImageDimensions> {
    if bytes.len() < 8 {
        return None;
    }
    // WHY: the TIFF says at its head in which order it writes its numbers.
    let gross = match &bytes[0..2] {
        b"II" => false,
        b"MM" => true,
        _ => return None,
    };
    let magic = if gross {
        be_u16(bytes, 2)?
    } else {
        le_u16(bytes, 2)?
    };
    if magic != 42 {
        return None;
    }
    let verzeichnis = if gross {
        be_u32(bytes, 4)? as usize
    } else {
        le_u32(bytes, 4)? as usize
    };
    if verzeichnis + 2 > bytes.len() {
        return None;
    }
    let anzahl = if gross {
        be_u16(bytes, verzeichnis)? as usize
    } else {
        le_u16(bytes, verzeichnis)? as usize
    };
    let mut breite = None;
    let mut hoehe = None;
    for nummer in 0..anzahl {
        let at = verzeichnis + 2 + nummer * 12;
        if at + 12 > bytes.len() {
            return None;
        }
        let tag = if gross {
            be_u16(bytes, at)?
        } else {
            le_u16(bytes, at)?
        };
        // WHY: the tag 256 carries the width, the tag 257 the height.
        if tag != 0x0100 && tag != 0x0101 {
            continue;
        }
        let art = if gross {
            be_u16(bytes, at + 2)?
        } else {
            le_u16(bytes, at + 2)?
        };
        let wert = match art {
            3 => {
                // WHY: a short number lies in the first two bytes of the
                //       field of the value.
                if gross {
                    be_u16(bytes, at + 8)? as u32
                } else {
                    le_u16(bytes, at + 8)? as u32
                }
            }
            4 => {
                if gross {
                    be_u32(bytes, at + 8)?
                } else {
                    le_u32(bytes, at + 8)?
                }
            }
            _ => continue,
        };
        if tag == 0x0100 {
            breite = Some(wert);
        } else {
            hoehe = Some(wert);
        }
    }
    Some(ImageDimensions {
        width: breite?,
        height: hoehe?,
    })
}

/// Reads two bytes in the order of the network, the big end.
fn be_u16(bytes: &[u8], at: usize) -> Option<u16> {
    let stelle = bytes.get(at..at + 2)?;
    Some(u16::from_be_bytes([stelle[0], stelle[1]]))
}

/// Reads four bytes in the order of the network, the big end.
fn be_u32(bytes: &[u8], at: usize) -> Option<u32> {
    let stelle = bytes.get(at..at + 4)?;
    Some(u32::from_be_bytes([
        stelle[0], stelle[1], stelle[2], stelle[3],
    ]))
}

/// Reads two bytes in the order of the machine, the little end.
fn le_u16(bytes: &[u8], at: usize) -> Option<u16> {
    let stelle = bytes.get(at..at + 2)?;
    Some(u16::from_le_bytes([stelle[0], stelle[1]]))
}

/// Reads four bytes in the order of the machine, the little end.
fn le_u32(bytes: &[u8], at: usize) -> Option<u32> {
    let stelle = bytes.get(at..at + 4)?;
    Some(u32::from_le_bytes([
        stelle[0], stelle[1], stelle[2], stelle[3],
    ]))
}

/// Reads three bytes in the order of the machine, the little end.
fn le_u24(bytes: &[u8], at: usize) -> Option<u32> {
    let stelle = bytes.get(at..at + 3)?;
    Some(u32::from_le_bytes([stelle[0], stelle[1], stelle[2], 0]))
}

/// Reads four bytes as a signed number in the order of the machine.
fn le_i32(bytes: &[u8], at: usize) -> Option<i32> {
    le_u32(bytes, at).map(|wert| wert as i32)
}
