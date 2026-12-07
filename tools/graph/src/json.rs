//! Strict JSON reader and canonical JSON writers for graph-v0 documents.
//!
//! Reading follows `docs/architecture/graph.md` §8 (`E-PARSE`): UTF-8 without a
//! BOM, no duplicate object keys, integers only (no fractions, exponents, NaN or
//! Infinity). Objects are stored in a `BTreeMap`, so the key order of the input
//! never influences anything downstream.
//!
//! Writing reproduces the reference serialization of the Python checker
//! (`json.dumps(doc, ensure_ascii=False, sort_keys=True, indent=2) + "\n"`) and
//! the compact form used as fingerprint input (`separators=(",", ":")`).

use std::collections::BTreeMap;
use std::fmt;

/// A parsed JSON value. Numbers are restricted to `i64`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}

impl Value {
    /// JSON type name used in diagnostics.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Bool(_) => "boolean",
            Value::Int(_) => "integer",
            Value::Str(_) => "string",
            Value::Array(_) => "array",
            Value::Object(_) => "object",
        }
    }
}

/// A JSON syntax error, or a construct that graph-v0 forbids (`E-PARSE`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Byte offset in the input where the problem was found.
    pub offset: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at byte {}: {}", self.offset, self.message)
    }
}

impl std::error::Error for ParseError {}

/// Maximum nesting depth. graph-v0 documents nest at most 6 levels; the limit
/// only guards the recursive reader against stack exhaustion.
const MAX_DEPTH: usize = 64;

/// Parse a complete JSON document from raw bytes.
pub fn parse(raw: &[u8]) -> Result<Value, ParseError> {
    let text = std::str::from_utf8(raw).map_err(|e| ParseError {
        offset: e.valid_up_to(),
        message: "not valid UTF-8".to_string(),
    })?;
    if text.starts_with('\u{feff}') {
        return Err(ParseError {
            offset: 0,
            message: "byte order mark (BOM) is not allowed".to_string(),
        });
    }
    let mut p = Parser {
        s: text.as_bytes(),
        text,
        i: 0,
    };
    p.skip_ws();
    let v = p.value(0)?;
    p.skip_ws();
    if p.i != p.s.len() {
        return Err(p.err("extra data after the JSON value"));
    }
    Ok(v)
}

struct Parser<'a> {
    s: &'a [u8],
    text: &'a str,
    i: usize,
}

impl Parser<'_> {
    fn err(&self, message: &str) -> ParseError {
        ParseError {
            offset: self.i,
            message: message.to_string(),
        }
    }

    fn skip_ws(&mut self) {
        while let Some(&c) = self.s.get(self.i) {
            if matches!(c, b' ' | b'\t' | b'\n' | b'\r') {
                self.i += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }

    fn expect_literal(&mut self, lit: &str) -> Result<(), ParseError> {
        if self.s[self.i..].starts_with(lit.as_bytes()) {
            self.i += lit.len();
            Ok(())
        } else {
            Err(self.err("invalid literal"))
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, ParseError> {
        if depth > MAX_DEPTH {
            return Err(self.err("nesting is too deep"));
        }
        match self.peek() {
            None => Err(self.err("unexpected end of input")),
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => Ok(Value::Str(self.string()?)),
            Some(b't') => self.expect_literal("true").map(|_| Value::Bool(true)),
            Some(b'f') => self.expect_literal("false").map(|_| Value::Bool(false)),
            Some(b'n') => self.expect_literal("null").map(|_| Value::Null),
            Some(b'N') | Some(b'I') => Err(self.err("NaN and Infinity are not allowed")),
            Some(b'-') | Some(b'0'..=b'9') => self.number(),
            Some(_) => Err(self.err("unexpected character")),
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, ParseError> {
        self.i += 1; // '{'
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            return Ok(Value::Object(map));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(self.err("expected a string key"));
            }
            let key_at = self.i;
            let key = self.string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(self.err("expected ':'"));
            }
            self.i += 1;
            self.skip_ws();
            let v = self.value(depth + 1)?;
            if map.contains_key(&key) {
                return Err(ParseError {
                    offset: key_at,
                    message: format!("duplicate object key '{key}'"),
                });
            }
            map.insert(key, v);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    return Ok(Value::Object(map));
                }
                _ => return Err(self.err("expected ',' or '}'")),
            }
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, ParseError> {
        self.i += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.i += 1;
            return Ok(Value::Array(items));
        }
        loop {
            self.skip_ws();
            items.push(self.value(depth + 1)?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(self.err("expected ',' or ']'")),
            }
        }
    }

    fn number(&mut self) -> Result<Value, ParseError> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        match self.peek() {
            Some(b'0') => self.i += 1,
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.i += 1;
                }
            }
            _ => {
                return Err(if self.s[self.i..].starts_with(b"Infinity") {
                    self.err("NaN and Infinity are not allowed")
                } else {
                    self.err("invalid number")
                });
            }
        }
        if matches!(self.peek(), Some(b'.') | Some(b'e') | Some(b'E')) {
            return Err(ParseError {
                offset: start,
                message: "floating point numbers are not allowed (integers only)".to_string(),
            });
        }
        let digits = &self.text[start..self.i];
        digits
            .parse::<i64>()
            .map(Value::Int)
            .map_err(|_| ParseError {
                offset: start,
                message: format!("integer {digits} is out of the 64-bit signed range"),
            })
    }

    fn hex4(&mut self) -> Result<u32, ParseError> {
        let Some(chunk) = self.s.get(self.i..self.i + 4) else {
            return Err(self.err("truncated \\u escape"));
        };
        let mut v = 0u32;
        for &c in chunk {
            let d = (c as char)
                .to_digit(16)
                .ok_or_else(|| self.err("invalid \\u escape"))?;
            v = v * 16 + d;
        }
        self.i += 4;
        Ok(v)
    }

    fn string(&mut self) -> Result<String, ParseError> {
        self.i += 1; // opening quote
        let mut out = String::new();
        loop {
            let run_start = self.i;
            while let Some(&c) = self.s.get(self.i) {
                if c == b'"' || c == b'\\' || c < 0x20 {
                    break;
                }
                self.i += 1;
            }
            // Slicing at ASCII delimiters always lands on a char boundary.
            out.push_str(&self.text[run_start..self.i]);
            match self.peek() {
                None => return Err(self.err("unterminated string")),
                Some(b'"') => {
                    self.i += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.i += 1;
                    let Some(e) = self.peek() else {
                        return Err(self.err("unterminated escape"));
                    };
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.hex4()?;
                            let cp = if (0xD800..0xDC00).contains(&hi) {
                                if !self.s[self.i..].starts_with(b"\\u") {
                                    return Err(self.err("lone surrogate in \\u escape"));
                                }
                                self.i += 2;
                                let lo = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&lo) {
                                    return Err(self.err("lone surrogate in \\u escape"));
                                }
                                0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                            } else if (0xDC00..0xE000).contains(&hi) {
                                return Err(self.err("lone surrogate in \\u escape"));
                            } else {
                                hi
                            };
                            out.push(
                                char::from_u32(cp).ok_or_else(|| self.err("invalid code point"))?,
                            );
                        }
                        _ => return Err(self.err("invalid escape")),
                    }
                }
                Some(_) => return Err(self.err("control character in string")),
            }
        }
    }
}

/// Append a JSON string literal as Python's `json.dumps(..., ensure_ascii=False)` writes it.
fn write_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_pretty(out: &mut String, v: &Value, level: usize) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(n) => out.push_str(&n.to_string()),
        Value::Str(s) => write_str(out, s),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (k, item) in items.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                newline_indent(out, level + 1);
                write_pretty(out, item, level + 1);
            }
            newline_indent(out, level);
            out.push(']');
        }
        Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            // BTreeMap<String, _> iterates in byte order of UTF-8, which equals
            // Unicode code point order (Python's sort_keys=True).
            for (k, (key, item)) in map.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                newline_indent(out, level + 1);
                write_str(out, key);
                out.push_str(": ");
                write_pretty(out, item, level + 1);
            }
            newline_indent(out, level);
            out.push('}');
        }
    }
}

fn newline_indent(out: &mut String, level: usize) {
    out.push('\n');
    for _ in 0..level {
        out.push_str("  ");
    }
}

fn write_compact(out: &mut String, v: &Value) {
    match v {
        Value::Array(items) => {
            out.push('[');
            for (k, item) in items.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                write_compact(out, item);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            for (k, (key, item)) in map.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                write_str(out, key);
                out.push(':');
                write_compact(out, item);
            }
            out.push('}');
        }
        scalar => write_pretty(out, scalar, 0),
    }
}

/// Canonical on-disk serialization (graph.md §8): keys sorted by code point,
/// indent of two spaces, `": "` after keys, non-ASCII unescaped, UTF-8, one
/// trailing LF.
pub fn to_canonical_bytes(v: &Value) -> Vec<u8> {
    let mut out = String::new();
    write_pretty(&mut out, v, 0);
    out.push('\n');
    out.into_bytes()
}

/// Compact canonical JSON used as fingerprint input (graph.md §5.2, §8).
pub fn to_compact_bytes(v: &Value) -> Vec<u8> {
    let mut out = String::new();
    write_compact(&mut out, v);
    out.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obj(pairs: &[(&str, Value)]) -> Value {
        Value::Object(
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect(),
        )
    }

    #[test]
    fn rejects_forbidden_constructs() {
        for bad in [
            &b"{\"a\": 1, \"a\": 2}"[..],
            b"{\"a\": 1.5}",
            b"{\"a\": 1e3}",
            b"{\"a\": NaN}",
            b"{\"a\": -Infinity}",
            b"\xef\xbb\xbf{}",
            b"{\"a\": \"\\ud800\"}",
            b"{\"a\": \"x\ny\"}",
            b"{\"a\": 01}",
            b"{} {}",
            b"{\"a\": 99999999999999999999}",
            b"\xff",
        ] {
            assert!(parse(bad).is_err(), "{:?}", String::from_utf8_lossy(bad));
        }
    }

    #[test]
    fn parses_escapes_and_integers() {
        let v =
            parse(br#"{"s": "a\"\\\/\b\f\n\r\t\u00e9\ud83d\ude00", "n": -12, "z": 0}"#).unwrap();
        assert_eq!(
            v,
            obj(&[
                ("n", Value::Int(-12)),
                (
                    "s",
                    Value::Str("a\"\\/\u{8}\u{c}\n\r\té\u{1F600}".to_string())
                ),
                ("z", Value::Int(0)),
            ])
        );
    }

    #[test]
    fn writes_like_python_json_dumps() {
        // Expected strings were produced with Python 3:
        // json.dumps(v, ensure_ascii=False, sort_keys=True, indent=2) + "\n"
        let v = obj(&[
            ("b", Value::Array(vec![])),
            ("a", obj(&[])),
            (
                "c",
                Value::Array(vec![
                    Value::Str("\u{1}\u{1f}\u{7f}é\"\\/\u{8}\u{c}\n\r\t".to_string()),
                    Value::Int(-3),
                    Value::Bool(true),
                    Value::Null,
                ]),
            ),
            ("é", Value::Str("日本語".to_string())),
            ("Z", Value::Bool(false)),
        ]);
        let expected = "{\n  \"Z\": false,\n  \"a\": {},\n  \"b\": [],\n  \"c\": [\n    \"\\u0001\\u001f\u{7f}é\\\"\\\\/\\b\\f\\n\\r\\t\",\n    -3,\n    true,\n    null\n  ],\n  \"é\": \"日本語\"\n}\n";
        assert_eq!(String::from_utf8(to_canonical_bytes(&v)).unwrap(), expected);
        let compact = "{\"Z\":false,\"a\":{},\"b\":[],\"c\":[\"\\u0001\\u001f\u{7f}é\\\"\\\\/\\b\\f\\n\\r\\t\",-3,true,null],\"é\":\"日本語\"}";
        assert_eq!(String::from_utf8(to_compact_bytes(&v)).unwrap(), compact);
    }

    #[test]
    fn key_order_is_code_point_order() {
        // U+FF21 (fullwidth A) sorts after U+00E9 and after ASCII.
        let v = parse("{\"\u{ff21}\": 1, \"\u{e9}\": 2, \"z\": 3}".as_bytes()).unwrap();
        let s = String::from_utf8(to_compact_bytes(&v)).unwrap();
        assert_eq!(s, "{\"z\":3,\"\u{e9}\":2,\"\u{ff21}\":1}");
    }
}
