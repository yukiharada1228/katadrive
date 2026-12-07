//! Dummy adapter in Rust for testing the harness itself (Issue E05-01).
//!
//! It is NOT an implementation of the lighting specification. It implements
//! the small "toy behaviour" of docs/development/harness.md §6, identical to
//! the C dummy (tools/harness/c/src/dummy_adapter.c), so that the harness can
//! be tested with a correct and a deliberately wrong implementation in both
//! languages through the same command.
//!
//! Options:
//!   --bug <wrap|ack|tick|crash>   inject one deliberate defect
//!   --caps <c1,c2,...>            override the announced capabilities
#![forbid(unsafe_code)]

use std::io::{BufRead, Write};

const DEFAULT_CAPS: &str = "decision,deadline,state,inject,wide";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bug {
    None,
    Wrap,
    Ack,
    Tick,
    Crash,
}

struct Toy {
    bug: Bug,
    with_state: bool,
    mode: String,
    mode_param: String,
    confirmed: String,
    pending: Option<(u64, String)>,
    lux: String,
    next: u64,
    start: u64,
    input_deadline: u64,
    generated: bool,
    events: u64,
}

fn die(msg: &str) -> ! {
    eprintln!("kd-harness-dummy: {msg}");
    std::process::exit(2);
}

fn num(tok: &str) -> u64 {
    tok.parse()
        .unwrap_or_else(|_| die(&format!("not a number: {tok:?}")))
}

impl Toy {
    fn state(&self) -> String {
        let (pid, pb) = match &self.pending {
            Some((id, b)) => (id.to_string(), b.clone()),
            None => ("-".to_string(), "-".to_string()),
        };
        format!(
            " {} {} {} {} {} {} {}",
            self.mode, self.mode_param, self.confirmed, pid, pb, self.lux, self.next
        )
    }

    fn event(&mut self, seq: &str, ty: &str, arg: &str) -> String {
        self.events += 1;
        if self.bug == Bug::Crash && self.events == 2 {
            eprintln!("kd-harness-dummy: deliberate crash (--bug crash)");
            std::process::exit(3);
        }
        let needs_arg = matches!(ty, "REQ_MANUAL" | "ACK_OK" | "SAMPLE");
        if needs_arg && arg == "-" {
            return format!("ERROR {seq} missing argument for {ty}");
        }
        let (decision, reason, command) = match ty {
            "REQ_MANUAL" => {
                let id = self.next;
                self.next = if id >= 65535 {
                    if self.bug == Bug::Wrap { 0 } else { 1 }
                } else {
                    id + 1
                };
                self.mode = "MANUAL".to_string();
                self.mode_param = arg.to_string();
                self.pending = Some((id, arg.to_string()));
                ("ACCEPTED", "OK", format!("SET {id} {arg}"))
            }
            "ACK_OK" => {
                let matches = self.pending.as_ref().is_some_and(|(id, _)| *id == num(arg));
                if matches || self.bug == Bug::Ack {
                    if let Some((_, b)) = self.pending.take() {
                        self.confirmed = b;
                    }
                    ("ACCEPTED", "ACK_CONFIRMED", "NO_CHANGE - -".to_string())
                } else {
                    (
                        "IGNORED",
                        "STALE_OR_DUPLICATE_ACK",
                        "NO_CHANGE - -".to_string(),
                    )
                }
            }
            "SAMPLE" => {
                self.lux = arg.to_string();
                ("ACCEPTED", "OK", "NO_CHANGE - -".to_string())
            }
            _ => ("IGNORED", "TOY_UNHANDLED", "NO_CHANGE - -".to_string()),
        };
        let state = if self.with_state {
            self.state()
        } else {
            String::new()
        };
        format!("RESULT {seq} {decision} {reason} {command}{state}")
    }

    fn tick(&mut self, seq: &str, t: u64) -> String {
        let t_eff = if self.bug == Bug::Tick { t + 1 } else { t };
        if !self.generated && t_eff >= self.start + self.input_deadline {
            self.generated = true;
            format!("GENERATED {seq} 1 INPUT_TIMEOUT -")
        } else {
            format!("GENERATED {seq} 0")
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut bug = Bug::None;
    let mut caps = DEFAULT_CAPS.to_string();
    let mut i = 0;
    while i < args.len() {
        match (args[i].as_str(), args.get(i + 1).map(String::as_str)) {
            ("--bug", Some(b)) => {
                bug = match b {
                    "wrap" => Bug::Wrap,
                    "ack" => Bug::Ack,
                    "tick" => Bug::Tick,
                    "crash" => Bug::Crash,
                    _ => die(&format!("unknown bug {b:?}")),
                };
                i += 2;
            }
            ("--caps", Some(c)) => {
                caps = c.to_string();
                i += 2;
            }
            (other, _) => die(&format!("unknown argument {other:?}")),
        }
    }
    let caps: Vec<&str> = caps.split(',').filter(|c| !c.is_empty()).collect();
    let mut toy = Toy {
        bug,
        with_state: caps.contains(&"state"),
        mode: "OFF".to_string(),
        mode_param: "-".to_string(),
        confirmed: "-".to_string(),
        pending: None,
        lux: "-".to_string(),
        next: 1,
        start: 0,
        input_deadline: 0,
        generated: false,
        events: 0,
    };

    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let mut reply = |line: &str| {
        writeln!(out, "{line}")
            .and_then(|_| out.flush())
            .unwrap_or_else(|_| std::process::exit(0));
    };
    let hello = format!("KDH 1 dummy-rust {}", caps.join(" "));
    reply(hello.trim_end());

    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap_or_else(|e| die(&e.to_string()));
        let f: Vec<&str> = line.split(' ').collect();
        match f.as_slice() {
            ["BEGIN", "decision", _id] => reply("OK"),
            ["BEGIN", "deadline", _id, start, input, _ack] => {
                toy.start = num(start);
                toy.input_deadline = num(input);
                reply("OK");
            }
            ["INIT", mode, mode_param, confirmed, pid, pb, lux, next] => {
                toy.mode = mode.to_string();
                toy.mode_param = mode_param.to_string();
                toy.confirmed = confirmed.to_string();
                toy.pending = if *pid == "-" {
                    None
                } else {
                    Some((num(pid), pb.to_string()))
                };
                toy.lux = lux.to_string();
                toy.next = num(next);
                reply("OK");
            }
            ["EVENT", seq, ty, arg] => {
                let r = toy.event(seq, ty, arg);
                reply(&r);
            }
            ["NOTIFY", seq, ..] if f.len() == 8 => reply(&format!("OK {seq}")),
            ["TICK", seq, t] => {
                let r = toy.tick(seq, num(t));
                reply(&r);
            }
            ["END"] => std::process::exit(0),
            _ => die(&format!("unexpected request {line:?}")),
        }
    }
}
