//! Shared helpers of the kd-impact integration tests.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use kd_graph::json::{self, Value};

pub fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn read(rel: &str) -> Vec<u8> {
    std::fs::read(repo().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

pub fn parse(raw: &[u8]) -> Value {
    json::parse(raw).expect("valid JSON")
}

pub fn get<'a>(v: &'a Value, key: &str) -> &'a Value {
    match v {
        Value::Object(m) => m.get(key).unwrap_or_else(|| panic!("missing key {key}")),
        _ => panic!("not an object when reading {key}"),
    }
}

pub fn opt<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

pub fn str_of(v: &Value) -> &str {
    match v {
        Value::Str(s) => s,
        _ => panic!("not a string: {v:?}"),
    }
}

pub fn arr(v: &Value) -> &[Value] {
    match v {
        Value::Array(a) => a,
        _ => panic!("not an array"),
    }
}

pub fn int(v: &Value) -> i64 {
    match v {
        Value::Int(n) => *n,
        _ => panic!("not an integer"),
    }
}

pub fn obj(v: &Value) -> &std::collections::BTreeMap<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => panic!("not an object"),
    }
}

pub struct Case {
    pub name: String,
    pub base: String,
    pub head: String,
    pub base_commit: String,
    pub head_commit: String,
    pub expected: String,
}

pub fn cases() -> Vec<Case> {
    let doc = parse(&read("testdata/impact/engine-cases/cases.json"));
    arr(get(&doc, "cases"))
        .iter()
        .map(|c| Case {
            name: str_of(get(c, "name")).into(),
            base: str_of(get(c, "base")).into(),
            head: str_of(get(c, "head")).into(),
            base_commit: str_of(get(c, "base_commit")).into(),
            head_commit: str_of(get(c, "head_commit")).into(),
            expected: str_of(get(c, "expected")).into(),
        })
        .collect()
}

pub fn commits(c: &Case) -> kd_impact::Commits {
    kd_impact::Commits {
        base: c.base_commit.clone(),
        head: c.head_commit.clone(),
    }
}

pub fn placeholder_commits() -> kd_impact::Commits {
    kd_impact::Commits {
        base: "1".repeat(40),
        head: "2".repeat(40),
    }
}
