use std::path::Path;

const UNESCAPED: &[u8] = b"/-_.~";

pub fn escape(path: &Path) -> String {
    path.as_os_str().as_encoded_bytes().iter().map(|&byte| escape_byte(byte)).collect()
}

fn escape_byte(byte: u8) -> String {
    if byte.is_ascii_alphanumeric() || UNESCAPED.contains(&byte) {
        return char::from(byte).to_string();
    }

    format!("%{byte:02X}")
}
