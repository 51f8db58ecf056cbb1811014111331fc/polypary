use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::time::Duration;

use serde_json::{Value, json};

use super::server::{Server, file_uri};
use super::servers::Question;
use crate::shared::lines::{line_of, line_starts};
use crate::shared::place::{Answer, Place};

const FILE_SCHEME: &[u8] = b"file://";
const RETRY_PAUSE: Duration = Duration::from_millis(100);
const ESCAPE_DIGITS: usize = 2;
const HEXADECIMAL: u32 = 16;

impl Server {
    pub fn definitions(
        &mut self,
        dialect: &str,
        question: &Question,
    ) -> Result<Vec<Answer>, String> {
        let document = file_uri(question.path);
        self.notify(
            "textDocument/didOpen",
            json!({
                "textDocument": {
                    "uri": document,
                    "languageId": dialect,
                    "version": 1,
                    "text": question.text,
                },
            }),
        )?;

        let positions = positions(&document, question);

        loop {
            let replies = self.ask("textDocument/definition", positions.clone())?;
            let answers: Vec<Answer> =
                replies.iter().map(|reply| read_answer(reply, &document)).collect();

            if answers.iter().any(Option::is_some) || !self.has_time_to_retry() {
                return Ok(answers);
            }

            std::thread::sleep(RETRY_PAUSE);
        }
    }
}

fn positions(document: &str, question: &Question) -> Vec<Value> {
    let starts = line_starts(question.text);
    let position = |&offset: &usize| {
        let line = line_of(&starts, offset);
        let character = question.text[starts[line]..offset].encode_utf16().count();

        json!({
            "textDocument": { "uri": document },
            "position": { "line": line, "character": character },
        })
    };

    question.offsets.iter().map(position).collect()
}

fn read_answer(reply: &Value, document: &str) -> Answer {
    let locations = reply.as_array().map_or(std::slice::from_ref(reply), Vec::as_slice);
    let known: Vec<&Value> = locations.iter().filter(|location| location.is_object()).collect();

    if known.is_empty() {
        return None;
    }

    Some(known.into_iter().filter_map(|location| read_place(location, document)).collect())
}

fn read_place(location: &Value, document: &str) -> Option<Place> {
    let target = decode(location["uri"].as_str().or(location["targetUri"].as_str())?);
    let range = location.get("targetSelectionRange").unwrap_or(&location["range"]);
    let start = &range["start"];
    let line = start["line"].as_u64()? as usize;

    if target == decode(document) {
        return Some(Place { other_file: None, line });
    }

    let is_whole_file = line == 0 && start["character"] == 0;

    if is_whole_file {
        return None;
    }

    let file = OsString::from_vec(target.strip_prefix(FILE_SCHEME)?.to_vec());

    Some(Place { other_file: Some(file.into()), line })
}

fn decode(uri: &str) -> Vec<u8> {
    let mut decoded = vec![];
    let mut rest = uri.as_bytes();

    while let Some((&byte, after)) = rest.split_first() {
        match escaped_byte(byte, after) {
            Some(escaped) => {
                decoded.push(escaped);
                rest = &after[ESCAPE_DIGITS..];
            }
            None => {
                decoded.push(byte);
                rest = after;
            }
        }
    }

    decoded
}

fn escaped_byte(byte: u8, after: &[u8]) -> Option<u8> {
    let digits = after.get(..ESCAPE_DIGITS).filter(|_| byte == b'%')?;

    u8::from_str_radix(std::str::from_utf8(digits).ok()?, HEXADECIMAL).ok()
}
