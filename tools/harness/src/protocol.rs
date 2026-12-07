//! The adapter protocol `kdh/1` (docs/development/harness.md §3).
//!
//! Every implementation under test is wrapped by an adapter: a separate
//! process that reads one request line on standard input and answers with one
//! response line on standard output. Lines are ASCII, fields are separated by
//! single spaces, and `-` stands for "none" (JSON null). The same text protocol
//! is used for every language so that no implementation gets a richer or
//! poorer interface than another (Risk in Issue E05-01: adapter fairness).

use crate::json::Json;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const PROTOCOL_NAME: &str = "KDH";
pub const PROTOCOL_VERSION: &str = "1";
/// Token used for "none" / JSON null.
pub const NONE_TOKEN: &str = "-";

/// Capabilities an adapter may announce in its hello line.
pub const KNOWN_CAPABILITIES: [&str; 5] = ["decision", "deadline", "state", "inject", "wide"];

/// A token is a non-empty run of printable ASCII without spaces, and not `-`
/// (which is reserved for null).
pub fn is_token(s: &str) -> bool {
    !s.is_empty() && s != NONE_TOKEN && s.bytes().all(|b| b.is_ascii_graphic())
}

/// Encode a scalar JSON value as a protocol field.
pub fn encode(v: &Json) -> String {
    match v {
        Json::Null => NONE_TOKEN.to_string(),
        Json::Int(n) => n.to_string(),
        Json::Str(s) => s.clone(),
        // Golden loading only admits null, integers and tokens (golden::scalar).
        other => other.to_compact(),
    }
}

/// Decode a protocol field: `-` is null, a decimal integer is an integer,
/// anything else is a string. Integer-looking strings therefore compare as
/// integers on both sides, which is what the golden data uses.
pub fn decode(tok: &str) -> Json {
    if tok == NONE_TOKEN {
        return Json::Null;
    }
    let digits = tok.strip_prefix('-').unwrap_or(tok);
    let canonical = !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'))
        && tok != "-0";
    if canonical && let Ok(n) = tok.parse::<i64>() {
        return Json::Int(n);
    }
    Json::Str(tok.to_string())
}

/// The adapter's first line: `KDH 1 <name> <capability>...`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hello {
    pub name: String,
    pub capabilities: Vec<String>,
}

impl Hello {
    pub fn has(&self, cap: &str) -> bool {
        self.capabilities.iter().any(|c| c == cap)
    }

    pub fn parse(line: &str) -> Result<Hello, String> {
        let f: Vec<&str> = line.split(' ').collect();
        if f.len() < 3 || f[0] != PROTOCOL_NAME {
            return Err(format!(
                "expected hello \"{PROTOCOL_NAME} {PROTOCOL_VERSION} <name> <caps>...\", got {line:?}"
            ));
        }
        if f[1] != PROTOCOL_VERSION {
            return Err(format!(
                "unsupported protocol version {:?} (harness speaks {PROTOCOL_VERSION})",
                f[1]
            ));
        }
        if !is_token(f[2]) {
            return Err(format!("invalid adapter name {:?}", f[2]));
        }
        let mut caps = Vec::new();
        for c in &f[3..] {
            if !KNOWN_CAPABILITIES.contains(c) {
                return Err(format!("unknown capability {c:?}"));
            }
            caps.push(c.to_string());
        }
        Ok(Hello {
            name: f[2].to_string(),
            capabilities: caps,
        })
    }
}

/// How an adapter session ended badly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionError {
    Timeout(Duration),
    Closed,
    Io(String),
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionError::Timeout(d) => write!(f, "no response within {} ms", d.as_millis()),
            SessionError::Closed => f.write_str("adapter closed its standard output (exited?)"),
            SessionError::Io(e) => write!(f, "I/O error: {e}"),
        }
    }
}

/// One running adapter process (one scenario per process).
pub struct Session {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    stderr: Option<JoinHandle<String>>,
    timeout: Duration,
    /// Request/response transcript (`> ` sent, `< ` received), for the report.
    pub transcript: Vec<String>,
}

const MAX_STDERR: usize = 4096;
const MAX_LINE: usize = 64 * 1024;

impl Session {
    pub fn spawn(argv: &[String], timeout: Duration) -> Result<Session, String> {
        let (program, args) = argv.split_first().ok_or("empty adapter command")?;
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot start adapter {program:?}: {e}"))?;
        let stdout = child.stdout.take().ok_or("no stdout")?;
        let mut stderr_pipe = child.stderr.take().ok_or("no stderr")?;
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                let mut buf = Vec::new();
                match reader
                    .by_ref()
                    .take(MAX_LINE as u64)
                    .read_until(b'\n', &mut buf)
                {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let line = String::from_utf8_lossy(&buf)
                            .trim_end_matches(['\n', '\r'])
                            .to_string();
                        if tx.send(line).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        let stderr = thread::spawn(move || {
            let mut all = Vec::new();
            let _ = stderr_pipe.read_to_end(&mut all);
            let text = String::from_utf8_lossy(&all).to_string();
            if text.len() > MAX_STDERR {
                let mut cut = text.len() - MAX_STDERR;
                while !text.is_char_boundary(cut) {
                    cut += 1;
                }
                format!("...{}", &text[cut..])
            } else {
                text
            }
        });
        let stdin = child.stdin.take();
        Ok(Session {
            child,
            stdin,
            lines: rx,
            stderr: Some(stderr),
            timeout,
            transcript: Vec::new(),
        })
    }

    /// Wait for the next line from the adapter.
    pub fn recv(&mut self) -> Result<String, SessionError> {
        match self.lines.recv_timeout(self.timeout) {
            Ok(line) => {
                self.transcript.push(format!("< {line}"));
                Ok(line)
            }
            Err(RecvTimeoutError::Timeout) => Err(SessionError::Timeout(self.timeout)),
            Err(RecvTimeoutError::Disconnected) => Err(SessionError::Closed),
        }
    }

    pub fn send(&mut self, line: &str) -> Result<(), SessionError> {
        self.transcript.push(format!("> {line}"));
        let stdin = self.stdin.as_mut().ok_or(SessionError::Closed)?;
        writeln!(stdin, "{line}")
            .and_then(|_| stdin.flush())
            .map_err(|e| SessionError::Io(e.to_string()))
    }

    /// Send a request and wait for its single response line.
    pub fn request(&mut self, line: &str) -> Result<String, SessionError> {
        self.send(line)?;
        self.recv()
    }

    /// Close stdin, wait for exit (killing on timeout) and return
    /// (exit description, success, captured stderr).
    pub fn finish(mut self) -> (String, bool, String) {
        drop(self.stdin.take());
        let deadline = Instant::now() + self.timeout;
        let status = loop {
            match self.child.try_wait() {
                Ok(Some(s)) => break Some(s),
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
                Ok(None) | Err(_) => {
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                    break None;
                }
            }
        };
        let stderr = self
            .stderr
            .take()
            .and_then(|h| h.join().ok())
            .unwrap_or_default();
        match status {
            Some(s) if s.success() => ("exit code 0".to_string(), true, stderr),
            Some(s) => (
                s.code()
                    .map(|c| format!("exit code {c}"))
                    .unwrap_or_else(|| "terminated by a signal".to_string()),
                false,
                stderr,
            ),
            None => ("killed after timeout".to_string(), false, stderr),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_and_values_round_trip() {
        for v in [
            Json::Null,
            Json::Int(0),
            Json::Int(4_294_967_295),
            Json::Int(-5),
            Json::str("ACK_OK"),
        ] {
            assert_eq!(decode(&encode(&v)), v);
        }
        assert_eq!(decode("007"), Json::str("007"));
        assert_eq!(decode("-0"), Json::str("-0"));
        assert_eq!(
            decode("99999999999999999999"),
            Json::str("99999999999999999999")
        );
        assert!(is_token("FAULT"));
        assert!(!is_token("-"));
        assert!(!is_token("a b"));
        assert!(!is_token(""));
        assert!(!is_token("日本"));
    }

    #[test]
    fn hello_parsing() {
        let h = Hello::parse("KDH 1 demo decision state").unwrap();
        assert_eq!(h.name, "demo");
        assert!(h.has("state"));
        assert!(!h.has("inject"));
        assert!(Hello::parse("KDH 2 demo decision").is_err());
        assert!(Hello::parse("HELLO 1 demo").is_err());
        assert!(Hello::parse("KDH 1 demo teleport").is_err());
        assert!(Hello::parse("KDH 1").is_err());
    }
}
