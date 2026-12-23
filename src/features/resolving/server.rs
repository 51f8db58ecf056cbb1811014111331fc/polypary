use std::io::BufReader;
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::messages::{read_message, write_message};
use crate::shared::uri::escape;

const TIME_LIMIT: Duration = Duration::from_secs(20);
const TOO_SLOW: &str = "stopped or took too long";
const SETTINGS_REQUEST: &str = "workspace/configuration";
const STATUS_MESSAGE: &str = "experimental/serverStatus";

pub struct Server {
    child: Child,
    input: ChildStdin,
    messages: Receiver<Value>,
    deadline: Instant,
    last_id: usize,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    pub fn start(mut command: Command, folder: &Path, options: Value) -> Result<Self, String> {
        let mut child = command.current_dir(folder).spawn().map_err(|error| error.to_string())?;
        let input = child.stdin.take().unwrap();
        let messages = read_in_background(child.stdout.take().unwrap());
        let deadline = Instant::now() + TIME_LIMIT;
        let mut server = Self { child, input, messages, deadline, last_id: 0 };
        server.initialize(folder, options)?;

        Ok(server)
    }

    fn initialize(&mut self, folder: &Path, options: Value) -> Result<(), String> {
        let root = file_uri(folder);
        let params = json!({
            "processId": std::process::id(),
            "rootUri": root,
            "workspaceFolders": [{ "uri": root, "name": "root" }],
            "capabilities": { "experimental": { "serverStatusNotification": true } },
            "initializationOptions": options,
        });
        self.ask("initialize", vec![params])?;

        self.notify("initialized", json!({}))
    }

    pub fn wait_until_loaded(&mut self) -> Result<(), String> {
        loop {
            let message = self.next_message()?;
            self.answer_without_preference(&message)?;

            if message["method"] == STATUS_MESSAGE && message["params"]["quiescent"] == true {
                return Ok(());
            }
        }
    }

    pub fn has_time_to_retry(&self) -> bool {
        self.deadline >= Instant::now() + TIME_LIMIT / 2
    }

    pub fn notify(&mut self, method: &str, params: Value) -> Result<(), String> {
        self.send(json!({ "method": method, "params": params }))
    }

    pub fn ask(&mut self, method: &str, questions: Vec<Value>) -> Result<Vec<Value>, String> {
        let first_id = self.last_id + 1;
        let mut replies = vec![Value::Null; questions.len()];
        let mut waiting = questions.len();
        self.last_id += questions.len();

        for (at, params) in questions.into_iter().enumerate() {
            self.send(json!({ "id": first_id + at, "method": method, "params": params }))?;
        }

        while waiting > 0 {
            let mut message = self.next_message()?;

            if message.get("method").is_some() {
                self.answer_without_preference(&message)?;
            } else if let Some(reply) = reply_slot(&message, first_id, &mut replies) {
                *reply = message["result"].take();
                waiting -= 1;
            }
        }

        Ok(replies)
    }

    fn next_message(&self) -> Result<Value, String> {
        let time_left = self.deadline.saturating_duration_since(Instant::now());

        self.messages.recv_timeout(time_left).map_err(|_| TOO_SLOW.to_owned())
    }

    fn answer_without_preference(&mut self, request: &Value) -> Result<(), String> {
        let Some(id) = request.get("id") else { return Ok(()) };
        let settings =
            request["params"]["items"].as_array().filter(|_| request["method"] == SETTINGS_REQUEST);
        let result = settings.map_or(Value::Null, |items| vec![Value::Null; items.len()].into());

        self.send(json!({ "id": id, "result": result }))
    }

    fn send(&mut self, mut message: Value) -> Result<(), String> {
        message["jsonrpc"] = "2.0".into();

        write_message(&mut self.input, &message).map_err(|error| error.to_string())
    }
}

fn read_in_background(output: ChildStdout) -> Receiver<Value> {
    let (send, messages) = channel();
    let mut output = BufReader::new(output);

    std::thread::spawn(move || {
        while let Some(message) = read_message(&mut output) {
            if send.send(message).is_err() {
                break;
            }
        }
    });

    messages
}

fn reply_slot<'a>(
    message: &Value,
    first_id: usize,
    replies: &'a mut [Value],
) -> Option<&'a mut Value> {
    let id = message["id"].as_u64()? as usize;

    replies.get_mut(id.checked_sub(first_id)?)
}

pub fn file_uri(path: &Path) -> String {
    format!("file://{}", escape(path))
}
