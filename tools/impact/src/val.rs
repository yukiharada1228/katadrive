//! Small helpers to build `kd_graph::json::Value` trees. Objects are
//! `BTreeMap`s, so key order never depends on insertion order.

use std::collections::BTreeMap;

use kd_graph::json::Value;
use kd_graph::{AttrValue, Evidence, Location};

pub fn s(v: &str) -> Value {
    Value::Str(v.to_string())
}

pub fn opt_s(v: Option<&str>) -> Value {
    v.map_or(Value::Null, s)
}

pub fn int(n: usize) -> Value {
    Value::Int(i64::try_from(n).unwrap_or(i64::MAX))
}

pub fn obj<const N: usize>(pairs: [(&str, Value); N]) -> Value {
    Value::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

pub fn strs<'a, I: IntoIterator<Item = &'a str>>(items: I) -> Value {
    Value::Array(items.into_iter().map(s).collect())
}

pub fn location(l: &Location) -> Value {
    let mut m = BTreeMap::from([("path".to_string(), s(&l.path))]);
    if let Some(a) = &l.anchor {
        m.insert("anchor".into(), s(a));
    }
    if let Some(n) = l.line_start {
        m.insert("line_start".into(), Value::Int(n));
    }
    if let Some(n) = l.line_end {
        m.insert("line_end".into(), Value::Int(n));
    }
    Value::Object(m)
}

pub fn evidence(e: &Evidence) -> Value {
    obj([
        ("extractor", s(&e.extractor)),
        ("method", s(&e.method)),
        ("source", location(&e.source)),
    ])
}

pub fn attr(a: &AttrValue) -> Value {
    match a {
        AttrValue::Str(v) => s(v),
        AttrValue::Int(n) => Value::Int(*n),
        AttrValue::Bool(b) => Value::Bool(*b),
        AttrValue::StrList(l) => strs(l.iter().map(String::as_str)),
    }
}

pub fn attrs(m: &BTreeMap<String, AttrValue>) -> Value {
    Value::Object(m.iter().map(|(k, v)| (k.clone(), attr(v))).collect())
}
