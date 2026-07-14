use std::collections::HashMap;
use std::fmt::Debug;

/// Binary VDF Value
#[derive(Clone)]
pub enum BinaryVdfValue {
    None(HashMap<String, BinaryVdfValue>), // nested document
    String(String),
    WString(String),
    Int(i32),
    Float(f32),
    Color([u8; 4]),
    UInt64(u64),
    Ptr(u32)
}

impl Default for BinaryVdfValue {
    fn default() -> Self {
        BinaryVdfValue::None(HashMap::new()) // wrap the HashMap in the `None` variant
    }
}

impl Debug for BinaryVdfValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&print_binary_vdf(self, None, 0))
    }
}

/// Pretty-print a BinaryVdfValue with indentation
pub fn print_binary_vdf(root: &BinaryVdfValue, current_key: Option<&String>, indent: usize) -> String {
    let indent_str = "  ".repeat(indent);
    let key = current_key.cloned().unwrap_or_default();

    match root {
        BinaryVdfValue::None(sub_map) => {
            let response = &mut format!("{}{}: {{\n", indent_str, key);
            for (subkey, value) in sub_map {
                response.push_str(&print_binary_vdf(value, Some(subkey), indent + 1));
            }
            response.push_str(&format!("{}}}\n", indent_str));
            response.clone()
        }
        BinaryVdfValue::String(s) => format!("{}{}: \"{}\"\n", indent_str, key, s),
        BinaryVdfValue::Int(i) => format!("{}{}: {}\n", indent_str, key, i),
        BinaryVdfValue::Float(f) => format!("{}{}: {}\n", indent_str, key, f),
        BinaryVdfValue::Color(rgba) => format!(
            "{}{}: rgba({}, {}, {}, {})\n",
            indent_str, key, rgba[0], rgba[1], rgba[2], rgba[3]
        ),
        BinaryVdfValue::UInt64(u) => format!("{}{}: {}\n", indent_str, key, u),
        BinaryVdfValue::WString(s) => format!("{}{}: \"{}\"\n", indent_str, key, s),
        BinaryVdfValue::Ptr(p) => format!("{}{}: \"{}\"\n", indent_str, key, p),
    }
}
