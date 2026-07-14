use std::collections::HashMap;
use std::io::{self, Cursor, Read, Seek};
use byteorder::{LittleEndian, ReadBytesExt};
use crate::binary_vdf_parser::{parse_string_table, BinaryVdfParser, BinaryVdfParserOptions};
use crate::binary_vdf_value::BinaryVdfValue;
use crate::utils::read_valve_magic;

#[derive(Debug)]
#[allow(dead_code)]
pub struct AppInfoSection {
    pub app_id: u32,
    pub size: u32,
    pub info_state: u32,
    pub last_updated: u32,
    pub pics_token: u64,
    pub appinfo_sha1: [u8; 20],
    pub vdfbin_sha1: [u8; 20],
    pub change_number: u32,
    pub vdf: BinaryVdfValue
}

#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct AppInfoFile {
    pub version: u32,
    pub string_table: Option<Vec<String>>,
    pub apps: HashMap<u32, AppInfoSection>
}

pub fn parse_appinfo<R: Read + Seek>(reader: &mut R) -> io::Result<AppInfoFile> {
    let magic = read_valve_magic(reader, 0x075644)?;

    let mut file = AppInfoFile {
        version: magic.version as u32,
        string_table: None,
        apps: HashMap::new(),
    };

    let _universe = reader.read_u32::<LittleEndian>()?;

    if magic.version >= 41 {
        let string_table_offset = reader.read_u64::<LittleEndian>()?;
        file.string_table = Some(parse_string_table(reader, string_table_offset)?);
    }
    let parser_opts = &BinaryVdfParserOptions {
        string_table: file.string_table.clone()
    };

    loop {
        let app_id = match reader.read_u32::<LittleEndian>() {
            Ok(id) => id,
            Err(e) => { if e.kind() == io::ErrorKind::UnexpectedEof { break; } else { return Err(e); } }
        };
        if app_id == 0 { break; }

        let size = reader.read_u32::<LittleEndian>()?;
        let mut section_buf = vec![0u8; size as usize];
        reader.read_exact(&mut section_buf)?;
        let mut cursor = Cursor::new(section_buf);

        let info_state = cursor.read_u32::<LittleEndian>()?;
        let last_updated = cursor.read_u32::<LittleEndian>()?;
        let pics_token = cursor.read_u64::<LittleEndian>()?;
        let mut appinfo_sha1 = [0u8; 20];
        cursor.read_exact(&mut appinfo_sha1)?;
        let change_number = cursor.read_u32::<LittleEndian>()?;

        let mut vdfbin_sha1 = [0u8; 20];
        cursor.read_exact(&mut vdfbin_sha1)?;

        let mut vdf_buf = Vec::new();
        cursor.read_to_end(&mut vdf_buf)?;

        let vdf = BinaryVdfParser::parse_with_opts(&mut Cursor::new(vdf_buf), parser_opts).unwrap_or_else(|_| BinaryVdfValue::default());

        file.apps.insert(app_id, AppInfoSection {
            app_id,
            info_state,
            last_updated,
            pics_token,
            appinfo_sha1,
            vdfbin_sha1,
            size,
            change_number,
            vdf,
        });
    }

    Ok(file)
}
