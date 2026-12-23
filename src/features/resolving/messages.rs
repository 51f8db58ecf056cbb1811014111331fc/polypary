use std::io::{BufRead, Write};

use serde_json::Value;

const LENGTH_HEADER: &str = "Content-Length";

pub fn write_message(to: &mut impl Write, message: &Value) -> std::io::Result<()> {
    let body = message.to_string();
    write!(to, "{LENGTH_HEADER}: {}\r\n\r\n{body}", body.len())?;

    to.flush()
}

pub fn read_message(from: &mut impl BufRead) -> Option<Value> {
    let mut body = vec![0; read_length(from)?];
    from.read_exact(&mut body).ok()?;

    serde_json::from_slice(&body).ok()
}

fn read_length(from: &mut impl BufRead) -> Option<usize> {
    let mut length = 0;

    loop {
        let mut line = String::new();

        if from.read_line(&mut line).ok()? == 0 {
            return None;
        }

        if line.trim().is_empty() {
            return Some(length);
        }

        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case(LENGTH_HEADER)
        {
            length = value.trim().parse().ok()?;
        }
    }
}
