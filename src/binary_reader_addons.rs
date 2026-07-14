use std::io;
use std::io::{Error, ErrorKind, Read};
use byteorder::{LittleEndian, ReadBytesExt};

pub trait BinaryReaderAddons {
    fn read_wstring(&mut self) -> io::Result<Option<String>>;
    fn read_null_terminated_string(&mut self) -> io::Result<String>;
    fn read_string_from_table(&mut self, string_table: &Vec<String>) -> io::Result<String>;
}

impl<T: Read> BinaryReaderAddons for T {
    /// Equivalent to the C++ PACKTYPE_WSTRING case
    fn read_wstring(&mut self) -> io::Result<Option<String>> {
        let length = self.read_i16::<LittleEndian>()?;

        if length < 0 {
            // C++: silently ignore → None
            return Ok(None);
        }

        if length == 0 {
            return Ok(Some(String::new()));
        }

        let mut raw_units = Vec::with_capacity(length as usize);
        for _ in 0..length {
            let unit = self.read_u16::<LittleEndian>()?;
            raw_units.push(unit);
        }

        Ok(Some(String::from_utf16_lossy(&raw_units)))
    }

    fn read_null_terminated_string(&mut self) -> io::Result<String> {
        let mut bytes = Vec::new();

        loop {
            let b = match self.read_u8() {
                Ok(v) => v,
                Err(ref e) if e.kind() == ErrorKind::UnexpectedEof => break, // EOF
                Err(e) => return Err(e)
            };
            if b == 0 { break; } // Null byte
            bytes.push(b);
        }
        String::from_utf8(bytes).map_err(|e| Error::new(ErrorKind::InvalidData, e))
    }

    fn read_string_from_table(&mut self, string_table: &Vec<String>) -> io::Result<String> {
        // Read 4 bytes for symbol/index (assuming 32-bit index in binary)
        let index = self.read_u32::<LittleEndian>()?;
        // Look up string in table
        if let Some(name) = string_table.get(index as usize) {
            return Ok(name.clone())
        }
        Err(Error::new(ErrorKind::InvalidData, format!("Invalid string table index: {}", index)))
    }
}
