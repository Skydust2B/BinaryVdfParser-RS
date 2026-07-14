use std::{env, io};
use std::io::{Error, Read};
use std::path::PathBuf;
use byteorder::{LittleEndian, ReadBytesExt};

#[allow(dead_code)]
pub struct MagicHeader {
    pub ident: u32,
    pub version: u8,
}

/// Helps reading magic from valve's binary files
pub fn read_valve_magic<R: Read>(reader: &mut R, expected_ident: u32) -> io::Result<MagicHeader> {
    let raw = reader.read_u32::<LittleEndian>()?;
    let version = (raw & 0xFF) as u8;
    let ident = raw >> 8;

    if ident != expected_ident {
        return Err(Error::new(io::ErrorKind::InvalidData,
                              format!("Invalid ident: expected {:06X}, got {:06X}", expected_ident, ident)));
    }

    Ok(MagicHeader { ident, version })
}

pub fn get_steam_path() -> Option<PathBuf> {
    let home = env::var_os("HOME")?;
    let base = PathBuf::from(home);
    // Common Linux locations (the first usually exists)
    let candidates = [
        base.join(".local/share/Steam"),
        base.join(".steam/steam"),
    ];
    candidates.into_iter().find(|p| p.exists())
}
