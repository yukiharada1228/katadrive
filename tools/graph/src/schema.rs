//! Conversion of a parsed JSON value into a [`Document`], checking the rules of
//! `docs/schemas/graph-v0.schema.json`. Violations inside `edges` are reported
//! as `E-INVALID-EDGE`, all others as `E-SCHEMA` (graph.md §9).

use std::collections::BTreeMap;

use crate::diag::{Diagnostic, ErrorCode};
use crate::ids;
use crate::json::Value;
use crate::model::{
    Analysis, AttrValue, Document, Edge, EdgeKind, Evidence, Extractor, Gap, Location, Node,
    NodeKind, Origin, SCHEMA_ID, Supersedes, UnknownReason,
};

type Map = BTreeMap<String, Value>;

/// Convert and check. Returns every schema violation found.
pub fn document_from_value(v: &Value) -> Result<Document, Vec<Diagnostic>> {
    let mut c = Ctx { errs: Vec::new() };
    let doc = c.document(v);
    match doc {
        Some(d) if c.errs.is_empty() => Ok(d),
        _ => Err(c.errs),
    }
}

struct Ctx {
    errs: Vec<Diagnostic>,
}

impl Ctx {
    fn err(&mut self, code: ErrorCode, path: &str, msg: impl Into<String>) {
        self.errs.push(Diagnostic::new(code, path, msg));
    }

    /// Check that `v` is an object with only `allowed` keys and all `required` keys.
    fn object<'v>(
        &mut self,
        v: &'v Value,
        code: ErrorCode,
        path: &str,
        allowed: &[&str],
        required: &[&str],
    ) -> Option<&'v Map> {
        let Value::Object(m) = v else {
            self.err(
                code,
                path,
                format!("expected an object, found {}", v.type_name()),
            );
            return None;
        };
        for k in m.keys() {
            if !allowed.contains(&k.as_str()) {
                self.err(code, path, format!("unknown property '{k}'"));
            }
        }
        for k in required {
            if !m.contains_key(*k) {
                self.err(code, path, format!("missing required property '{k}'"));
            }
        }
        Some(m)
    }

    /// A string property (absence is reported by `object` when required).
    fn string(&mut self, m: &Map, key: &str, code: ErrorCode, path: &str) -> Option<String> {
        match m.get(key)? {
            Value::Str(s) => Some(s.clone()),
            other => {
                self.err(
                    code,
                    &format!("{path}/{key}"),
                    format!("expected a string, found {}", other.type_name()),
                );
                None
            }
        }
    }

    fn node_id(&mut self, m: &Map, key: &str, code: ErrorCode, path: &str) -> Option<String> {
        let id = self.string(m, key, code, path)?;
        if let Some(problem) = ids::node_id_problem(&id) {
            self.err(
                code,
                &format!("{path}/{key}"),
                format!("invalid node ID '{id}': {problem}"),
            );
            return None;
        }
        Some(id)
    }

    fn config_id(&mut self, m: &Map, key: &str, code: ErrorCode, path: &str) -> Option<String> {
        let id = self.node_id(m, key, code, path)?;
        if !id.starts_with("config:") {
            self.err(
                code,
                &format!("{path}/{key}"),
                format!("'{id}' is not a Config ID (config:...)"),
            );
            return None;
        }
        Some(id)
    }

    fn array<'v>(
        &mut self,
        m: &'v Map,
        key: &str,
        code: ErrorCode,
        path: &str,
    ) -> Option<&'v [Value]> {
        match m.get(key)? {
            Value::Array(a) => Some(a),
            other => {
                self.err(
                    code,
                    &format!("{path}/{key}"),
                    format!("expected an array, found {}", other.type_name()),
                );
                None
            }
        }
    }

    fn document(&mut self, v: &Value) -> Option<Document> {
        const KEYS: [&str; 8] = [
            "schema",
            "schema_version",
            "note",
            "configuration",
            "extractors",
            "nodes",
            "edges",
            "analysis_gaps",
        ];
        let code = ErrorCode::Schema;
        let m = self.object(
            v,
            code,
            "",
            &KEYS,
            &[
                "schema",
                "schema_version",
                "configuration",
                "extractors",
                "nodes",
                "edges",
                "analysis_gaps",
            ],
        )?;
        if let Some(s) = self.string(m, "schema", code, "")
            && s != SCHEMA_ID
        {
            self.err(code, "/schema", format!("must be '{SCHEMA_ID}'"));
        }
        let schema_version = self.string(m, "schema_version", code, "");
        if let Some(sv) = &schema_version
            && !ids::schema_version_ok(sv)
        {
            self.err(
                code,
                "/schema_version",
                format!("unsupported schema_version '{sv}' (this reader accepts 0.1.z only)"),
            );
        }
        let note = if m.contains_key("note") {
            self.string(m, "note", code, "")
        } else {
            None
        };
        let configuration = self.config_id(m, "configuration", code, "");

        let mut extractors = Vec::new();
        if let Some(arr) = self.array(m, "extractors", code, "") {
            if arr.is_empty() {
                self.err(code, "/extractors", "at least one extractor is required");
            }
            for (i, x) in arr.iter().enumerate() {
                if let Some(e) = self.extractor(x, &format!("/extractors/{i}")) {
                    extractors.push(e);
                }
            }
        }
        let mut nodes = Vec::new();
        if let Some(arr) = self.array(m, "nodes", code, "") {
            for (i, x) in arr.iter().enumerate() {
                if let Some(n) = self.node(x, &format!("/nodes/{i}")) {
                    nodes.push(n);
                }
            }
        }
        let mut edges = Vec::new();
        if let Some(arr) = self.array(m, "edges", ErrorCode::InvalidEdge, "") {
            for (i, x) in arr.iter().enumerate() {
                if let Some(e) = self.edge(x, &format!("/edges/{i}")) {
                    edges.push(e);
                }
            }
        }
        let mut analysis_gaps = Vec::new();
        if let Some(arr) = self.array(m, "analysis_gaps", code, "") {
            for (i, x) in arr.iter().enumerate() {
                if let Some(g) = self.gap(x, &format!("/analysis_gaps/{i}")) {
                    analysis_gaps.push(g);
                }
            }
        }
        Some(Document {
            schema_version: schema_version?,
            note,
            configuration: configuration?,
            extractors,
            nodes,
            edges,
            analysis_gaps,
        })
    }

    fn extractor(&mut self, v: &Value, path: &str) -> Option<Extractor> {
        let code = ErrorCode::Schema;
        let keys = ["id", "name", "version"];
        let m = self.object(v, code, path, &keys, &keys)?;
        let id = self.string(m, "id", code, path);
        if let Some(id) = &id
            && !ids::token_ok(id)
        {
            self.err(
                code,
                &format!("{path}/id"),
                format!("invalid extractor ID '{id}'"),
            );
        }
        let name = self.string(m, "name", code, path);
        if name.as_deref() == Some("") {
            self.err(code, &format!("{path}/name"), "must not be empty");
        }
        let version = self.string(m, "version", code, path);
        if let Some(ver) = &version
            && !ids::semver_ok(ver)
        {
            self.err(
                code,
                &format!("{path}/version"),
                format!("invalid version '{ver}'"),
            );
        }
        Some(Extractor {
            id: id?,
            name: name?,
            version: version?,
        })
    }

    fn location(&mut self, v: &Value, code: ErrorCode, path: &str) -> Option<Location> {
        let keys = ["path", "anchor", "line_start", "line_end"];
        let m = self.object(v, code, path, &keys, &["path"])?;
        let p = self.string(m, "path", code, path);
        if let Some(p) = &p
            && !ids::repo_path_ok(p)
        {
            self.err(
                code,
                &format!("{path}/path"),
                format!("'{p}' is not a repository-relative POSIX path"),
            );
        }
        let anchor = if m.contains_key("anchor") {
            let a = self.string(m, "anchor", code, path);
            if let Some(a) = &a {
                let n = a.chars().count();
                if n == 0 || n > 256 {
                    self.err(code, &format!("{path}/anchor"), "length must be 1..=256");
                }
            }
            a
        } else {
            None
        };
        let line = |key: &str, this: &mut Ctx| -> Option<i64> {
            match m.get(key)? {
                Value::Int(n) if *n >= 1 => Some(*n),
                Value::Int(_) => {
                    this.err(code, &format!("{path}/{key}"), "must be >= 1");
                    None
                }
                other => {
                    this.err(
                        code,
                        &format!("{path}/{key}"),
                        format!("expected an integer, found {}", other.type_name()),
                    );
                    None
                }
            }
        };
        let line_start = line("line_start", self);
        let line_end = line("line_end", self);
        if m.contains_key("line_end") && !m.contains_key("line_start") {
            self.err(code, path, "line_end requires line_start");
        }
        Some(Location {
            path: p?,
            anchor,
            line_start,
            line_end,
        })
    }

    fn evidence(&mut self, v: &Value, code: ErrorCode, path: &str) -> Option<Evidence> {
        let keys = ["extractor", "method", "source"];
        let m = self.object(v, code, path, &keys, &keys)?;
        let extractor = self.string(m, "extractor", code, path);
        if let Some(x) = &extractor
            && !ids::token_ok(x)
        {
            self.err(
                code,
                &format!("{path}/extractor"),
                format!("invalid extractor ID '{x}'"),
            );
        }
        let method = self.string(m, "method", code, path);
        if let Some(x) = &method
            && !ids::token_ok(x)
        {
            self.err(
                code,
                &format!("{path}/method"),
                format!("invalid method '{x}'"),
            );
        }
        let source = m
            .get("source")
            .and_then(|s| self.location(s, code, &format!("{path}/source")));
        Some(Evidence {
            extractor: extractor?,
            method: method?,
            source: source?,
        })
    }

    /// `analysis` and `unknown_reason` (schema `$defs/unknownReasonRule`).
    fn analysis(&mut self, m: &Map, code: ErrorCode, path: &str) -> Option<Analysis> {
        let status = self.string(m, "analysis", code, path);
        let reason = if m.contains_key("unknown_reason") {
            let r = self.string(m, "unknown_reason", code, path);
            match r.as_deref().map(|s| (s, UnknownReason::parse(s))) {
                Some((_, Some(r))) => Some(r),
                Some((s, None)) => {
                    self.err(
                        code,
                        &format!("{path}/unknown_reason"),
                        format!("unknown unknown_reason '{s}'"),
                    );
                    None
                }
                None => None,
            }
        } else {
            None
        };
        match status.as_deref() {
            Some("resolved") => {
                if m.contains_key("unknown_reason") {
                    self.err(
                        code,
                        &format!("{path}/unknown_reason"),
                        "unknown_reason is not allowed when analysis is resolved",
                    );
                    return None;
                }
                Some(Analysis::Resolved)
            }
            Some("unknown") => {
                if !m.contains_key("unknown_reason") {
                    self.err(
                        code,
                        path,
                        "analysis is unknown but unknown_reason is missing",
                    );
                }
                reason.map(Analysis::Unknown)
            }
            Some(other) => {
                self.err(
                    code,
                    &format!("{path}/analysis"),
                    format!("invalid analysis '{other}'"),
                );
                if m.contains_key("unknown_reason") {
                    self.err(
                        code,
                        &format!("{path}/unknown_reason"),
                        "unknown_reason is only allowed when analysis is unknown",
                    );
                }
                None
            }
            None => None,
        }
    }

    fn node(&mut self, v: &Value, path: &str) -> Option<Node> {
        const KEYS: [&str; 10] = [
            "id",
            "kind",
            "name",
            "origin",
            "analysis",
            "unknown_reason",
            "fingerprint",
            "location",
            "attributes",
            "supersedes",
        ];
        let code = ErrorCode::Schema;
        let m = self.object(
            v,
            code,
            path,
            &KEYS,
            &[
                "id",
                "kind",
                "name",
                "origin",
                "analysis",
                "fingerprint",
                "location",
                "attributes",
            ],
        )?;
        let id = self.node_id(m, "id", code, path);
        let kind = match self.string(m, "kind", code, path) {
            Some(k) => {
                let parsed = NodeKind::parse(&k);
                if parsed.is_none() {
                    self.err(
                        code,
                        &format!("{path}/kind"),
                        format!("unknown node kind '{k}'"),
                    );
                }
                parsed
            }
            None => None,
        };
        let name = self.string(m, "name", code, path);
        if name.as_deref() == Some("") {
            self.err(code, &format!("{path}/name"), "must not be empty");
        }
        let origin = match self.string(m, "origin", code, path).as_deref() {
            Some("declared") => Some(Origin::Declared),
            Some("extracted") => Some(Origin::Extracted),
            Some(o) => {
                self.err(
                    code,
                    &format!("{path}/origin"),
                    format!("node origin must be declared or extracted, found '{o}'"),
                );
                None
            }
            None => None,
        };
        let analysis = self.analysis(m, code, path);
        let fingerprint = match m.get("fingerprint") {
            Some(Value::Null) | None => None,
            Some(Value::Str(s)) if ids::fingerprint_ok(s) => Some(s.clone()),
            Some(other) => {
                self.err(
                    code,
                    &format!("{path}/fingerprint"),
                    format!(
                        "must be null or 'sha256:<64 lowercase hex>', found {}",
                        match other {
                            Value::Str(s) => format!("'{s}'"),
                            v => v.type_name().to_string(),
                        }
                    ),
                );
                None
            }
        };
        let location = match m.get("location") {
            Some(Value::Null) | None => None,
            Some(l) => self.location(l, code, &format!("{path}/location")),
        };
        let attributes = match m.get("attributes") {
            Some(a) => self.attributes(a, &format!("{path}/attributes")),
            None => None,
        };
        let mut supersedes = Vec::new();
        if m.contains_key("supersedes")
            && let Some(arr) = self.array(m, "supersedes", code, path)
        {
            if arr.is_empty() {
                self.err(code, &format!("{path}/supersedes"), "must not be empty");
            }
            for (j, x) in arr.iter().enumerate() {
                let sp = format!("{path}/supersedes/{j}");
                let keys = ["previous_id", "evidence"];
                let Some(sm) = self.object(x, code, &sp, &keys, &keys) else {
                    continue;
                };
                let prev = self.node_id(sm, "previous_id", code, &sp);
                let ev = sm
                    .get("evidence")
                    .and_then(|e| self.evidence(e, code, &format!("{sp}/evidence")));
                if let (Some(previous_id), Some(evidence)) = (prev, ev) {
                    supersedes.push(Supersedes {
                        previous_id,
                        evidence,
                    });
                }
            }
        }

        // Kind-specific rules (schema `node.allOf`).
        if let (Some(id), Some(kind)) = (&id, kind) {
            if ids::prefix_of(id) != kind.prefix() {
                self.err(
                    code,
                    &format!("{path}/id"),
                    format!(
                        "ID '{id}' does not have the prefix '{}:' of kind {}",
                        kind.prefix(),
                        kind.as_str()
                    ),
                );
            }
            if kind == NodeKind::Requirement && !ids::requirement_id_ok(id) {
                self.err(
                    code,
                    &format!("{path}/id"),
                    format!("'{id}' is not a valid requirement ID"),
                );
            }
        }
        if let (Some(kind), Some(attrs)) = (kind, &attributes) {
            let required: &[&str] = match kind {
                NodeKind::Requirement => &["text"],
                NodeKind::Transition => &["machine", "state", "event", "next_state"],
                NodeKind::Config => &["target", "features", "cfg"],
                _ => &[],
            };
            for k in required {
                if !attrs.contains_key(*k) {
                    self.err(
                        code,
                        &format!("{path}/attributes"),
                        format!("{} requires attribute '{k}'", kind.as_str()),
                    );
                }
            }
        }
        Some(Node {
            id: id?,
            kind: kind?,
            name: name?,
            origin: origin?,
            analysis: analysis?,
            fingerprint,
            location,
            attributes: attributes?,
            supersedes,
        })
    }

    fn attributes(&mut self, v: &Value, path: &str) -> Option<BTreeMap<String, AttrValue>> {
        let code = ErrorCode::Schema;
        let Value::Object(m) = v else {
            self.err(
                code,
                path,
                format!("expected an object, found {}", v.type_name()),
            );
            return None;
        };
        let mut out = BTreeMap::new();
        for (k, val) in m {
            if !ids::attr_name_ok(k) {
                self.err(code, path, format!("invalid attribute name '{k}'"));
                continue;
            }
            let a = match val {
                Value::Str(s) => AttrValue::Str(s.clone()),
                Value::Int(n) => AttrValue::Int(*n),
                Value::Bool(b) => AttrValue::Bool(*b),
                Value::Array(items) => {
                    let strs: Option<Vec<String>> = items
                        .iter()
                        .map(|x| match x {
                            Value::Str(s) => Some(s.clone()),
                            _ => None,
                        })
                        .collect();
                    match strs {
                        Some(l) => AttrValue::StrList(l),
                        None => {
                            self.err(
                                code,
                                &format!("{path}/{k}"),
                                "array attributes may contain strings only",
                            );
                            continue;
                        }
                    }
                }
                other => {
                    self.err(
                        code,
                        &format!("{path}/{k}"),
                        format!(
                            "attribute values are string, integer, boolean or array of strings; found {}",
                            other.type_name()
                        ),
                    );
                    continue;
                }
            };
            out.insert(k.clone(), a);
        }
        Some(out)
    }

    fn edge(&mut self, v: &Value, path: &str) -> Option<Edge> {
        const KEYS: [&str; 8] = [
            "kind",
            "from",
            "to",
            "origin",
            "analysis",
            "unknown_reason",
            "config",
            "evidence",
        ];
        let code = ErrorCode::InvalidEdge;
        let m = self.object(
            v,
            code,
            path,
            &KEYS,
            &[
                "kind", "from", "to", "origin", "analysis", "config", "evidence",
            ],
        )?;
        let kind = match self.string(m, "kind", code, path) {
            Some(k) => {
                let parsed = EdgeKind::parse(&k);
                if parsed.is_none() {
                    self.err(
                        code,
                        &format!("{path}/kind"),
                        format!("unknown edge kind '{k}'"),
                    );
                }
                parsed
            }
            None => None,
        };
        let from = self.node_id(m, "from", code, path);
        let to = self.node_id(m, "to", code, path);
        let origin = match self.string(m, "origin", code, path) {
            Some(o) => {
                let parsed = Origin::parse(&o);
                if parsed.is_none() {
                    self.err(
                        code,
                        &format!("{path}/origin"),
                        format!("invalid origin '{o}'"),
                    );
                }
                parsed
            }
            None => None,
        };
        let analysis = self.analysis(m, code, path);
        let config = self.config_id(m, "config", code, path);
        let mut evidence = Vec::new();
        if let Some(arr) = self.array(m, "evidence", code, path) {
            if arr.is_empty() {
                self.err(
                    code,
                    &format!("{path}/evidence"),
                    "an edge needs at least one evidence",
                );
            }
            for (j, x) in arr.iter().enumerate() {
                if let Some(e) = self.evidence(x, code, &format!("{path}/evidence/{j}")) {
                    evidence.push(e);
                }
            }
        }
        if let Some(kind) = kind {
            self.edge_rule(kind, from.as_deref(), to.as_deref(), origin, path);
        }
        Some(Edge {
            kind: kind?,
            from: from?,
            to: to?,
            origin: origin?,
            analysis: analysis?,
            config: config?,
            evidence,
        })
    }

    /// Allowed endpoints and origins per edge kind (graph.md §4, schema `edge.allOf`).
    fn edge_rule(
        &mut self,
        kind: EdgeKind,
        from: Option<&str>,
        to: Option<&str>,
        origin: Option<Origin>,
        path: &str,
    ) {
        use EdgeKind::*;
        const DE: &[Origin] = &[Origin::Declared, Origin::Extracted];
        const D: &[Origin] = &[Origin::Declared];
        const ANY: &[Origin] = &[Origin::Declared, Origin::Extracted, Origin::Inferred];
        let code = ErrorCode::InvalidEdge;
        let fp = from.map(ids::prefix_of);
        let tp = to.map(ids::prefix_of);
        let (origins, froms, tos): (&[Origin], Option<&[&str]>, Option<&[&str]>) = match kind {
            Contains => {
                if let (Some(f), Some(t)) = (fp, tp) {
                    let ok = match f {
                        "build" => {
                            ["type", "fn", "port", "adapter", "abi", "test", "proof"].contains(&t)
                        }
                        "type" => ["variant", "field", "fn"].contains(&t),
                        "variant" => t == "field",
                        _ => false,
                    };
                    if !ok {
                        self.err(
                            code,
                            path,
                            format!("contains is not allowed from '{f}:' to '{t}:'"),
                        );
                    }
                }
                (DE, None, None)
            }
            DependsOn => (
                ANY,
                Some(&[
                    "type", "variant", "field", "fn", "tr", "port", "adapter", "abi", "test",
                    "proof", "build",
                ]),
                Some(&[
                    "type", "variant", "field", "fn", "inv", "port", "adapter", "abi", "config",
                    "build",
                ]),
            ),
            Refines => (D, Some(&["req"]), Some(&["req"])),
            Implements => (
                D,
                Some(&[
                    "type", "variant", "field", "fn", "tr", "inv", "port", "adapter", "abi",
                ]),
                Some(&["req", "inv"]),
            ),
            Verifies => (
                D,
                Some(&["test", "proof"]),
                Some(&[
                    "req", "tr", "inv", "type", "variant", "field", "fn", "port", "adapter", "abi",
                ]),
            ),
            DeclaresTransition => (D, Some(&["fn"]), Some(&["tr"])),
            SourceState | TargetState | TriggeredBy => (DE, Some(&["tr"]), Some(&["variant"])),
            Binds => (DE, Some(&["adapter", "abi"]), Some(&["port", "fn", "type"])),
            GeneratedFrom => (DE, Some(&["artifact"]), None),
        };
        if let (Some(allowed), Some(f)) = (froms, fp)
            && !allowed.contains(&f)
        {
            self.err(
                code,
                &format!("{path}/from"),
                format!("{} may not start at a '{f}:' node", kind.as_str()),
            );
        }
        if let (Some(allowed), Some(t)) = (tos, tp)
            && !allowed.contains(&t)
        {
            self.err(
                code,
                &format!("{path}/to"),
                format!("{} may not end at a '{t}:' node", kind.as_str()),
            );
        }
        if let Some(o) = origin
            && !origins.contains(&o)
        {
            self.err(
                code,
                &format!("{path}/origin"),
                format!("{} does not allow origin '{}'", kind.as_str(), o.as_str()),
            );
        }
    }

    fn gap(&mut self, v: &Value, path: &str) -> Option<Gap> {
        let code = ErrorCode::Schema;
        let keys = ["scope", "reason", "config", "detail"];
        let m = self.object(v, code, path, &keys, &keys)?;
        let scope = self.node_id(m, "scope", code, path);
        let reason = match self.string(m, "reason", code, path) {
            Some(r) => {
                let parsed = UnknownReason::parse(&r);
                if parsed.is_none() {
                    self.err(
                        code,
                        &format!("{path}/reason"),
                        format!("unknown reason '{r}'"),
                    );
                }
                parsed
            }
            None => None,
        };
        let config = self.config_id(m, "config", code, path);
        let detail = self.string(m, "detail", code, path);
        if detail.as_deref() == Some("") {
            self.err(code, &format!("{path}/detail"), "must not be empty");
        }
        Some(Gap {
            scope: scope?,
            reason: reason?,
            config: config?,
            detail: detail?,
        })
    }
}
