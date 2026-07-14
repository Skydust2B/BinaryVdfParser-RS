// Binary VDF parser, mainly based on https://github.com/ValveSoftware/source-sdk-2013/blob/master/src/tier1/kvpacker.cpp

use std::collections::HashMap;
use std::{io};
use std::io::{Error, ErrorKind, Read, Seek, SeekFrom};
use byteorder::{LittleEndian, ReadBytesExt};
use crate::binary_reader_addons::BinaryReaderAddons;
use crate::binary_vdf_value::BinaryVdfValue;

pub struct BinaryVdfParserOptions {
    pub string_table: Option<Vec<String>>
}

pub struct BinaryVdfParser {}

impl BinaryVdfParser {

    pub fn parse<R: Read>(reader: &mut R) -> io::Result<BinaryVdfValue> {
        Self::parse_internal(reader, None, 0)
    }

    pub fn parse_with_opts<R: Read>(reader: &mut R, options: &BinaryVdfParserOptions) -> io::Result<BinaryVdfValue> {
        Self::parse_internal(reader, Some(options), 0)
    }

    fn parse_internal<R: Read>(reader: &mut R, options: Option<&BinaryVdfParserOptions>, depth: usize) -> io::Result<BinaryVdfValue> {
        if depth > 100 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "Binary VDF: maximum recursion depth exceeded",
            ));
        }

        let string_table = options.as_ref().and_then(|a| a.string_table.as_ref());
        let mut map = HashMap::new();

        loop {
            let type_byte = reader.read_u8()?;

            if type_byte == 0x08 {
                // https://github.com/ValveSoftware/source-sdk-2013/blob/68c8b82fdcb41b8ad5abde9fe1f0654254217b8e/src/tier1/KeyValues.cpp#L2715
                // This is basically an EOF marker
                break; // TYPE_NUMTYPE
            }

            let name = {
                if let Some(table) = string_table {
                    reader.read_string_from_table(table)?
                } else {
                    reader.read_null_terminated_string()?
                }
            };

            let value = match type_byte {
                0x00 => Self::parse_internal(reader, options, depth + 1)?, // nested
                0x01 => BinaryVdfValue::String(reader.read_null_terminated_string().unwrap_or_default()), // TYPE_STRING
                0x02 => BinaryVdfValue::Int(reader.read_i32::<LittleEndian>().unwrap_or(0)), // TYPE_INT
                0x03 => BinaryVdfValue::Float(reader.read_f32::<LittleEndian>().unwrap_or(0.0)), // TYPE_FLOAT
                0x04 => BinaryVdfValue::Ptr(reader.read_u32::<LittleEndian>()?), // TYPE_PTR
                0x05 => match reader.read_wstring()? { // TYPE_WSTRING
                    Some(s) => BinaryVdfValue::WString(s),
                    None => continue, // skip negative-length WString
                },
                0x06 => { // TYPE_COLOR
                    let mut rgba = [0u8; 4];
                    if reader.read_exact(&mut rgba).is_ok() {
                        BinaryVdfValue::Color(rgba)
                    } else {
                        BinaryVdfValue::Color([0, 0, 0, 0])
                    }
                }
                0x07 => BinaryVdfValue::UInt64(reader.read_u64::<LittleEndian>().unwrap_or(0)), // TYPE_UINT64
                _ => {
                    eprintln!("Warning: unsupported type {:02X} for key '{}'", type_byte, name);
                    continue;
                }
            };

            map.insert(name, value);
        }
        Ok(BinaryVdfValue::None(map))
    }
}

/// Parse the string table at the given offset in the file.
pub fn parse_string_table<R: Read + Seek>(reader: &mut R, offset: u64) -> io::Result<Vec<String>> {
    // Seek to the string table
    let original_pos = reader.stream_position()?;
    reader.seek(SeekFrom::Start(offset))?;

    // First 4 bytes: number of strings in the table (u32)
    let num_strings = reader.read_u32::<LittleEndian>()?;

    let mut strings = Vec::with_capacity(num_strings as usize);

    for _ in 0..num_strings {
        let string = reader.read_null_terminated_string()?;
        strings.push(string);
    }
    reader.seek(SeekFrom::Start(original_pos))?;

    Ok(strings)
}
