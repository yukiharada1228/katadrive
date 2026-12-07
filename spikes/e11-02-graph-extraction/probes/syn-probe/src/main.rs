//! Throwaway syntax-only extractor for the E11-02 spike.
//!
//! Reads `src/lib.rs` (following out-of-line `mod x;`) and `tests/*.rs` of a
//! crate directory with `syn`, and prints a sorted JSON document of nodes,
//! edges and "unknown" findings. Everything is syntactic: no macro expansion,
//! no name resolution beyond same-crate name matching, no cfg evaluation.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use quote::ToTokens;
use serde_json::{Value, json};
use syn::visit::Visit;
use syn::{Attribute, Expr, Item, spanned::Spanned};

#[derive(Default)]
struct Out {
    nodes: BTreeMap<String, Value>,
    edges: BTreeSet<(String, String, String, String)>, // from, to, kind, status
    unknowns: BTreeSet<(String, String, String)>,      // at, kind, detail
    matches: Vec<Value>,
    // Raw facts used to resolve names after all files are read.
    enums: BTreeMap<String, Vec<String>>, // enum name -> variant ids
    fns: BTreeMap<String, Vec<String>>,   // fn name -> fn ids
    traits: BTreeMap<String, String>,     // trait name -> id
    pending_paths: Vec<(String, Vec<String>)>, // fn id, path segments
    pending_calls: Vec<(String, Vec<String>)>,
    pending_impls: Vec<(String, String)>, // impl id, trait last segment
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

fn cfgs(attrs: &[Attribute]) -> Vec<String> {
    attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg"))
        .map(|a| a.meta.to_token_stream().to_string())
        .collect()
}

fn doc_tags(attrs: &[Attribute]) -> Vec<String> {
    let mut tags = Vec::new();
    for a in attrs.iter().filter(|a| a.path().is_ident("doc")) {
        if let syn::Meta::NameValue(nv) = &a.meta
            && let Expr::Lit(l) = &nv.value
            && let syn::Lit::Str(s) = &l.lit
        {
            let t = s.value();
            let t = t.trim();
            for key in ["Requirement:", "Verifies:"] {
                if let Some(rest) = t.strip_prefix(key) {
                    tags.push(format!("{key} {}", rest.trim()));
                }
            }
        }
    }
    tags
}

fn is_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| a.path().is_ident("test"))
}

struct Ctx<'a> {
    root: &'a Path,
    file: String,
    module: Vec<String>,
}

impl Ctx<'_> {
    fn path(&self, name: &str) -> String {
        let mut p = self.module.join("::");
        if !p.is_empty() {
            p.push_str("::");
        }
        p.push_str(name);
        p
    }
}

fn node(out: &mut Out, id: String, kind: &str, ctx: &Ctx, line: usize, attrs: &[Attribute]) {
    let mut v = json!({"id": id, "kind": kind, "file": ctx.file, "line": line});
    let c = cfgs(attrs);
    if !c.is_empty() {
        v["cfg"] = json!(c);
    }
    let d = doc_tags(attrs);
    if !d.is_empty() {
        v["doc_tags"] = json!(d);
    }
    out.nodes.insert(id, v);
}

/// Collects paths, calls, method calls, macros and match arms inside a fn body.
struct BodyVisitor<'o> {
    out: &'o mut Out,
    fn_id: String,
    file: String,
}

impl<'ast> Visit<'ast> for BodyVisitor<'_> {
    fn visit_expr_path(&mut self, e: &'ast syn::ExprPath) {
        let segs = e
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        self.out.pending_paths.push((self.fn_id.clone(), segs));
        syn::visit::visit_expr_path(self, e);
    }
    fn visit_pat(&mut self, p: &'ast syn::Pat) {
        let path = match p {
            syn::Pat::Path(pp) => Some(&pp.path),
            syn::Pat::TupleStruct(ts) => Some(&ts.path),
            syn::Pat::Struct(st) => Some(&st.path),
            _ => None,
        };
        if let Some(path) = path {
            let segs = path.segments.iter().map(|s| s.ident.to_string()).collect();
            self.out.pending_paths.push((self.fn_id.clone(), segs));
        }
        syn::visit::visit_pat(self, p);
    }
    fn visit_expr_call(&mut self, e: &'ast syn::ExprCall) {
        if let Expr::Path(p) = &*e.func {
            let segs = p
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect();
            self.out.pending_calls.push((self.fn_id.clone(), segs));
        }
        syn::visit::visit_expr_call(self, e);
    }
    fn visit_expr_method_call(&mut self, e: &'ast syn::ExprMethodCall) {
        self.out.unknowns.insert((
            self.fn_id.clone(),
            "method_call_unresolved".into(),
            format!(
                "{}:{} .{}() receiver type not resolved (trait/inherent dispatch unknown)",
                self.file,
                e.method.span().start().line,
                e.method
            ),
        ));
        syn::visit::visit_expr_method_call(self, e);
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        let name = m.path.to_token_stream().to_string();
        self.out.unknowns.insert((
            self.fn_id.clone(),
            "macro_not_expanded".into(),
            format!("{}:{} {}!", self.file, m.path.span().start().line, name),
        ));
        syn::visit::visit_macro(self, m);
    }
    fn visit_expr_match(&mut self, e: &'ast syn::ExprMatch) {
        let arms: Vec<Value> = e
            .arms
            .iter()
            .map(|a| {
                let mut v = json!({
                    "line": a.pat.span().start().line,
                    "pattern": a.pat.to_token_stream().to_string(),
                });
                let c = cfgs(&a.attrs);
                if !c.is_empty() {
                    v["cfg"] = json!(c);
                }
                v
            })
            .collect();
        self.out.matches.push(json!({
            "fn": self.fn_id,
            "file": self.file,
            "line": e.match_token.span.start().line,
            "scrutinee": e.expr.to_token_stream().to_string(),
            "arms": arms,
        }));
        syn::visit::visit_expr_match(self, e);
    }
}

fn walk_fn(out: &mut Out, ctx: &Ctx, id: &str, block: &syn::Block) {
    let mut v = BodyVisitor {
        out,
        fn_id: id.to_string(),
        file: ctx.file.clone(),
    };
    v.visit_block(block);
}

fn walk_items(out: &mut Out, ctx: &mut Ctx, items: &[Item], dir: &Path, test_file: bool) {
    for item in items {
        match item {
            Item::Mod(m) => {
                let name = m.ident.to_string();
                let id = format!("mod:{}", ctx.path(&name));
                node(
                    out,
                    id,
                    "Module",
                    ctx,
                    m.ident.span().start().line,
                    &m.attrs,
                );
                if let Some((_, inner)) = &m.content {
                    ctx.module.push(name);
                    walk_items(out, ctx, inner, dir, test_file);
                    ctx.module.pop();
                } else {
                    let file = [
                        dir.join(format!("{name}.rs")),
                        dir.join(&name).join("mod.rs"),
                    ]
                    .into_iter()
                    .find(|p| p.exists());
                    match file {
                        Some(f) => {
                            let ast = syn::parse_file(&fs::read_to_string(&f).unwrap()).unwrap();
                            let saved = std::mem::replace(&mut ctx.file, rel(ctx.root, &f));
                            ctx.module.push(name.clone());
                            walk_items(out, ctx, &ast.items, &dir.join(&name), test_file);
                            ctx.module.pop();
                            ctx.file = saved;
                        }
                        None => {
                            out.unknowns.insert((
                                ctx.path(&name),
                                "module_file_missing".into(),
                                ctx.file.clone(),
                            ));
                        }
                    }
                }
            }
            Item::Enum(e) => {
                let name = e.ident.to_string();
                let id = format!("type:{}", ctx.path(&name));
                node(
                    out,
                    id.clone(),
                    "DomainType(enum)",
                    ctx,
                    e.ident.span().start().line,
                    &e.attrs,
                );
                for v in &e.variants {
                    let vid = format!("variant:{}::{}", ctx.path(&name), v.ident);
                    node(
                        out,
                        vid.clone(),
                        "Variant",
                        ctx,
                        v.ident.span().start().line,
                        &v.attrs,
                    );
                    out.edges.insert((
                        id.clone(),
                        vid.clone(),
                        "has_variant".into(),
                        "syntactic".into(),
                    ));
                    out.enums.entry(name.clone()).or_default().push(vid);
                }
            }
            Item::Struct(s) => {
                let id = format!("type:{}", ctx.path(&s.ident.to_string()));
                node(
                    out,
                    id,
                    "DomainType(struct)",
                    ctx,
                    s.ident.span().start().line,
                    &s.attrs,
                );
            }
            Item::Trait(t) => {
                let id = format!("trait:{}", ctx.path(&t.ident.to_string()));
                node(
                    out,
                    id.clone(),
                    "Trait(Port?)",
                    ctx,
                    t.ident.span().start().line,
                    &t.attrs,
                );
                out.traits.insert(t.ident.to_string(), id);
            }
            Item::Fn(f) => {
                let name = f.sig.ident.to_string();
                let test = test_file && is_test(&f.attrs);
                let exported = f.sig.abi.is_some();
                let (prefix, kind) = if test {
                    ("test", "Test")
                } else if exported {
                    ("abi_export", "ABI(export)")
                } else {
                    ("fn", "Function")
                };
                let id = format!("{prefix}:{}", ctx.path(&name));
                node(
                    out,
                    id.clone(),
                    kind,
                    ctx,
                    f.sig.ident.span().start().line,
                    &f.attrs,
                );
                out.fns.entry(name).or_default().push(id.clone());
                walk_fn(out, ctx, &id, &f.block);
            }
            Item::Impl(i) => {
                let self_ty = i.self_ty.to_token_stream().to_string();
                let tr = i
                    .trait_
                    .as_ref()
                    .map(|(p, _)| p.segments.last().unwrap().ident.to_string());
                let id = format!(
                    "impl:{}::{}{}",
                    ctx.module.join("::"),
                    self_ty,
                    tr.as_ref().map(|t| format!(" as {t}")).unwrap_or_default()
                );
                node(
                    out,
                    id.clone(),
                    "Impl",
                    ctx,
                    i.impl_token.span.start().line,
                    &i.attrs,
                );
                if let Some(t) = tr {
                    out.pending_impls.push((id.clone(), t));
                }
                for it in &i.items {
                    if let syn::ImplItem::Fn(f) = it {
                        let fid =
                            format!("fn:{}::{}::{}", ctx.module.join("::"), self_ty, f.sig.ident);
                        node(
                            out,
                            fid.clone(),
                            "Function(method)",
                            ctx,
                            f.sig.ident.span().start().line,
                            &f.attrs,
                        );
                        out.edges.insert((
                            id.clone(),
                            fid.clone(),
                            "contains".into(),
                            "syntactic".into(),
                        ));
                        walk_fn(out, ctx, &fid, &f.block);
                    }
                }
            }
            Item::ForeignMod(fm) => {
                for it in &fm.items {
                    if let syn::ForeignItem::Fn(f) = it {
                        let id = format!("abi_import:{}", ctx.path(&f.sig.ident.to_string()));
                        node(
                            out,
                            id,
                            "ABI(import)",
                            ctx,
                            f.sig.ident.span().start().line,
                            &f.attrs,
                        );
                    }
                }
            }
            Item::Macro(m) => {
                let line = m.mac.path.span().start().line;
                if let Some(ident) = &m.ident {
                    let id = format!("macro:{}", ctx.path(&ident.to_string()));
                    node(out, id, "MacroDefinition", ctx, line, &m.attrs);
                } else {
                    let name = m.mac.path.to_token_stream().to_string();
                    out.unknowns.insert((
                        format!(
                            "mod:{}",
                            if ctx.module.is_empty() {
                                "crate".to_string()
                            } else {
                                ctx.module.join("::")
                            }
                        ),
                        "macro_not_expanded".into(),
                        format!(
                            "{}:{line} {name}! (items it generates are invisible)",
                            ctx.file
                        ),
                    ));
                }
            }
            Item::Const(c) => {
                let id = format!("const:{}", ctx.path(&c.ident.to_string()));
                node(out, id, "Const", ctx, c.ident.span().start().line, &c.attrs);
            }
            Item::Use(_) => {}
            other => {
                out.unknowns.insert((
                    format!(
                        "mod:{}",
                        if ctx.module.is_empty() {
                            "crate".to_string()
                        } else {
                            ctx.module.join("::")
                        }
                    ),
                    "item_kind_not_handled".into(),
                    format!("{}:{}", ctx.file, other.span().start().line),
                ));
            }
        }
    }
}

fn resolve(out: &mut Out) {
    for (fid, segs) in std::mem::take(&mut out.pending_paths) {
        if segs.len() >= 2 {
            let (ty, var) = (&segs[segs.len() - 2], &segs[segs.len() - 1]);
            let upper = |s: &str| s.chars().next().is_some_and(char::is_uppercase);
            if let Some(vs) = out.enums.get(ty)
                && let Some(v) = vs.iter().find(|v| v.ends_with(&format!("::{ty}::{var}")))
            {
                out.edges
                    .insert((fid, v.clone(), "refers".into(), "name_match".into()));
            } else if upper(ty) && upper(var) {
                // Looks like `Type::Variant`, but the type is not visible to a
                // syntax-only pass (e.g. generated by a macro or external).
                out.unknowns
                    .insert((fid, "path_unresolved".into(), segs.join("::")));
            }
        }
    }
    for (fid, segs) in std::mem::take(&mut out.pending_calls) {
        let last = segs.last().unwrap();
        match out.fns.get(last) {
            Some(c) if c.len() == 1 => {
                out.edges
                    .insert((fid, c[0].clone(), "calls".into(), "name_match".into()));
            }
            Some(c) => {
                out.unknowns
                    .insert((fid, "call_ambiguous".into(), format!("{last} -> {c:?}")));
            }
            None => {
                // Variant constructors (Mode::Fault(..)) are handled as paths.
                let is_variant = segs.len() >= 2 && out.enums.contains_key(&segs[segs.len() - 2]);
                if !is_variant {
                    out.unknowns.insert((
                        fid,
                        "call_external_or_unresolved".into(),
                        segs.join("::"),
                    ));
                }
            }
        }
    }
    for (iid, t) in std::mem::take(&mut out.pending_impls) {
        match out.traits.get(&t) {
            Some(tid) => {
                out.edges.insert((
                    iid,
                    tid.clone(),
                    "implements_trait".into(),
                    "name_match".into(),
                ));
            }
            None => {
                out.unknowns.insert((iid, "trait_external".into(), t));
            }
        }
    }
}

fn main() {
    let root = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("usage: syn-probe <crate-dir>"),
    );
    let mut out = Out::default();
    let lib = root.join("src/lib.rs");
    let ast = syn::parse_file(&fs::read_to_string(&lib).unwrap()).unwrap();
    let mut ctx = Ctx {
        root: &root,
        file: rel(&root, &lib),
        module: vec![],
    };
    walk_items(&mut out, &mut ctx, &ast.items, &root.join("src"), false);

    let mut tests: Vec<PathBuf> = fs::read_dir(root.join("tests"))
        .map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    tests.sort();
    for t in tests
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
    {
        let ast = syn::parse_file(&fs::read_to_string(t).unwrap()).unwrap();
        let stem = t.file_stem().unwrap().to_string_lossy().to_string();
        let mut ctx = Ctx {
            root: &root,
            file: rel(&root, t),
            module: vec![format!("tests/{stem}")],
        };
        walk_items(&mut out, &mut ctx, &ast.items, &root.join("tests"), true);
    }
    resolve(&mut out);

    let edges: Vec<Value> = out
        .edges
        .iter()
        .map(|(f, t, k, s)| json!({"from": f, "to": t, "kind": k, "method": "syn", "status": s}))
        .collect();
    let unknowns: Vec<Value> = out
        .unknowns
        .iter()
        .map(|(a, k, d)| json!({"at": a, "kind": k, "detail": d}))
        .collect();
    out.matches.sort_by_key(|a| a.to_string());
    let doc = json!({
        "extractor": "syn-probe (E11-02 spike)",
        "nodes": out.nodes.into_values().collect::<Vec<_>>(),
        "edges": edges,
        "match_expressions": out.matches,
        "unknown": unknowns,
    });
    println!("{}", serde_json::to_string_pretty(&doc).unwrap());
}
