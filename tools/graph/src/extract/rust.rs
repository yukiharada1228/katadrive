//! Limited syntax extraction with `syn` (ADR-0011 decision 1): types,
//! variants, fields and functions of the `lib` and `bin` targets of a package.
//!
//! Two passes:
//!
//! 1. **Collect**: walk the module tree from the target's root file (following
//!    `mod x;` to `x.rs` / `x/mod.rs`), evaluate `#[cfg]` against the
//!    configuration ([`super::cfg`]), and record per module the names it
//!    defines (types, traits, child modules) and its `use` declarations.
//! 2. **Build**: create nodes and `contains`/`depends_on` edges. Type paths in
//!    field types, type aliases and function signatures are resolved with the
//!    module tables only (no type inference, no macro expansion).
//!
//! Anything the passes cannot represent is reported through the builder's
//! gaps and `unknown` marks (graph.md §7.2, §7.4); nothing is dropped silently.
//! Function bodies are never analysed, so every Function node is `unknown`
//! (`not_analyzed`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};
use quote::ToTokens;
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Attribute, Fields, ImplItem, Item, UseTree, Visibility};

use super::cfg::{CfgEnv, Tri, compact};
use super::{Builder, ExtractError};
use crate::model::{AttrValue, EdgeKind, NodeKind, UnknownReason};

/// One target to analyse.
pub struct TargetInput {
    /// BuildTarget node ID.
    pub build_id: String,
    pub crate_name: String,
    /// Absolute root source file.
    pub src_path: PathBuf,
    pub cfg: CfgEnv,
    /// Crate names usable in paths: crate name -> index of a local lib target
    /// (`Some`) or an external crate (`None`).
    pub crates: BTreeMap<String, Option<usize>>,
}

/// What a path names.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Res {
    /// A local type: its key (`crate::mod::Name`).
    Type(String),
    /// A local trait: its key.
    Trait(String),
    Module(usize, Vec<String>),
    /// The standard library, a primitive or a prelude type.
    Std,
    /// A crate outside the analysed set.
    External(String),
    /// A generic parameter in scope.
    Generic,
    Unresolved,
}

#[derive(Default)]
struct Scope {
    types: BTreeMap<String, String>,
    traits: BTreeMap<String, String>,
    modules: BTreeSet<String>,
    /// alias -> (leading `::`, path segments as written)
    uses: BTreeMap<String, (bool, Vec<String>)>,
    globs: Vec<(bool, Vec<String>)>,
}

/// An item kept from pass 1 for pass 2.
struct Pending {
    target: usize,
    module: Vec<String>,
    file: String,
    item: Item,
    /// Unknown `cfg` predicates of the item or an enclosing module.
    cfg_unknown: Vec<String>,
}

/// Types that need no import: primitives and the type names of the Rust
/// prelude. They are treated like the standard library (no edge).
const PRELUDE_TYPES: [&str; 22] = [
    "bool", "char", "str", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64",
    "i128", "isize", "f32", "f64", "Option", "Result", "Box", "Vec", "String",
];

const STD_CRATES: [&str; 4] = ["std", "core", "alloc", "proc_macro"];

pub struct Extractor<'a> {
    b: &'a mut Builder,
    targets: &'a [TargetInput],
    scopes: BTreeMap<(usize, Vec<String>), Scope>,
    pending: Vec<Pending>,
}

/// Token text of a syntax element without doc comments (`#[doc = ...]`),
/// used as fingerprint input: comments, whitespace and formatting are not part
/// of the token stream; attributes and macro calls are (graph.md §5.2).
/// A trailing comma before a closing delimiter is dropped as formatting,
/// except in `( x , )`, where it makes a one-element tuple.
fn fingerprint_of<T: ToTokens>(x: &T) -> String {
    let ts = normalize_tokens(x.to_token_stream());
    crate::fingerprint(ts.to_string().as_bytes())
}

fn normalize_tokens(ts: TokenStream) -> TokenStream {
    let trees: Vec<TokenTree> = ts.into_iter().collect();
    let mut out = Vec::with_capacity(trees.len());
    let mut i = 0;
    while i < trees.len() {
        if let TokenTree::Punct(p) = &trees[i]
            && p.as_char() == '#'
        {
            let mut j = i + 1;
            if let Some(TokenTree::Punct(b)) = trees.get(j)
                && b.as_char() == '!'
            {
                j += 1;
            }
            if let Some(TokenTree::Group(g)) = trees.get(j)
                && g.delimiter() == Delimiter::Bracket
                && matches!(g.stream().into_iter().next(), Some(TokenTree::Ident(id)) if id == "doc")
            {
                i = j + 1;
                continue;
            }
        }
        out.push(match &trees[i] {
            TokenTree::Group(g) => {
                let mut inner: Vec<TokenTree> = normalize_tokens(g.stream()).into_iter().collect();
                let is_comma =
                    |t: &TokenTree| matches!(t, TokenTree::Punct(p) if p.as_char() == ',');
                let commas = inner.iter().filter(|t| is_comma(t)).count();
                if inner.last().is_some_and(is_comma)
                    && (g.delimiter() != Delimiter::Parenthesis || commas > 1)
                {
                    inner.pop();
                }
                let mut ng = Group::new(g.delimiter(), inner.into_iter().collect());
                ng.set_span(g.span());
                TokenTree::Group(ng)
            }
            t => t.clone(),
        });
        i += 1;
    }
    out.into_iter().collect()
}

fn line_of<T: Spanned>(x: &T) -> (i64, i64) {
    let s = x.span();
    (s.start().line as i64, s.end().line as i64)
}

fn visibility(v: &Visibility) -> String {
    match v {
        Visibility::Public(_) => "pub".into(),
        Visibility::Inherited => "private".into(),
        other => compact(&other.to_token_stream().to_string()),
    }
}

fn item_attrs(item: &Item) -> &[Attribute] {
    match item {
        Item::Const(i) => &i.attrs,
        Item::Enum(i) => &i.attrs,
        Item::ExternCrate(i) => &i.attrs,
        Item::Fn(i) => &i.attrs,
        Item::ForeignMod(i) => &i.attrs,
        Item::Impl(i) => &i.attrs,
        Item::Macro(i) => &i.attrs,
        Item::Mod(i) => &i.attrs,
        Item::Static(i) => &i.attrs,
        Item::Struct(i) => &i.attrs,
        Item::Trait(i) => &i.attrs,
        Item::TraitAlias(i) => &i.attrs,
        Item::Type(i) => &i.attrs,
        Item::Union(i) => &i.attrs,
        Item::Use(i) => &i.attrs,
        _ => &[],
    }
}

fn is_test_fn(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| a.path().is_ident("test"))
}

fn join(parts: &[String]) -> String {
    parts.join("::")
}

fn key_of(crate_name: &str, module: &[String], name: &str) -> String {
    let mut k = String::from(crate_name);
    for m in module {
        k.push_str("::");
        k.push_str(m);
    }
    k.push_str("::");
    k.push_str(name);
    k
}

fn module_label(crate_name: &str, module: &[String]) -> String {
    if module.is_empty() {
        crate_name.to_string()
    } else {
        format!("{crate_name}::{}", join(module))
    }
}

fn path_segments(p: &syn::Path) -> Vec<String> {
    p.segments
        .iter()
        .map(|s| s.ident.unraw().to_string())
        .collect()
}

/// Flatten a `use` tree into (alias, path) pairs and glob paths.
fn flatten_use(
    tree: &UseTree,
    prefix: &mut Vec<String>,
    names: &mut Vec<(String, Vec<String>)>,
    globs: &mut Vec<Vec<String>>,
) {
    match tree {
        UseTree::Path(p) => {
            prefix.push(p.ident.unraw().to_string());
            flatten_use(&p.tree, prefix, names, globs);
            prefix.pop();
        }
        UseTree::Name(n) => {
            let name = n.ident.unraw().to_string();
            if name == "self" {
                if let Some(last) = prefix.last() {
                    names.push((last.clone(), prefix.clone()));
                }
            } else {
                let mut p = prefix.clone();
                p.push(name.clone());
                names.push((name, p));
            }
        }
        UseTree::Rename(r) => {
            let alias = r.rename.unraw().to_string();
            let name = r.ident.unraw().to_string();
            let mut p = prefix.clone();
            if name != "self" {
                p.push(name);
            }
            if alias != "_" {
                names.push((alias, p));
            }
        }
        UseTree::Glob(_) => globs.push(prefix.clone()),
        UseTree::Group(g) => {
            for t in &g.items {
                flatten_use(t, prefix, names, globs);
            }
        }
    }
}

/// Paths and macros found in a type or signature.
#[derive(Default)]
struct TypeRefs {
    /// (text, leading `::`, segments, has qualified self)
    paths: Vec<(String, bool, Vec<String>, bool)>,
    macros: Vec<String>,
}

impl<'ast> Visit<'ast> for TypeRefs {
    fn visit_type_path(&mut self, tp: &'ast syn::TypePath) {
        self.paths.push((
            compact(&tp.to_token_stream().to_string()),
            tp.path.leading_colon.is_some(),
            path_segments(&tp.path),
            tp.qself.is_some(),
        ));
        syn::visit::visit_type_path(self, tp);
    }

    fn visit_type_macro(&mut self, m: &'ast syn::TypeMacro) {
        self.macros
            .push(compact(&m.mac.path.to_token_stream().to_string()));
    }

    // Array lengths and const generic arguments are expressions: not analysed.
    fn visit_expr(&mut self, _e: &'ast syn::Expr) {}
}

/// Resolution context of a node.
struct Ctx<'c> {
    target: usize,
    module: &'c [String],
    generics: BTreeSet<String>,
    self_key: Option<String>,
}

fn generic_names(g: &syn::Generics, into: &mut BTreeSet<String>) {
    for p in &g.params {
        match p {
            syn::GenericParam::Type(t) => {
                into.insert(t.ident.unraw().to_string());
            }
            syn::GenericParam::Const(c) => {
                into.insert(c.ident.unraw().to_string());
            }
            _ => {}
        }
    }
}

impl<'a> Extractor<'a> {
    pub fn new(b: &'a mut Builder, targets: &'a [TargetInput]) -> Self {
        Extractor {
            b,
            targets,
            scopes: BTreeMap::new(),
            pending: Vec::new(),
        }
    }

    /// Run both passes over every target.
    pub fn run(mut self) -> Result<(), ExtractError> {
        for t in 0..self.targets.len() {
            let src = self.targets[t].src_path.clone();
            self.scopes.entry((t, Vec::new())).or_default();
            self.walk_file(t, Vec::new(), &src, Vec::new(), None)?;
        }
        let pending = std::mem::take(&mut self.pending);
        for p in &pending {
            self.build(p)?;
        }
        Ok(())
    }

    fn build_id(&self, t: usize) -> String {
        self.targets[t].build_id.clone()
    }

    // ------------------------------------------------------------------
    // Pass 1: collect
    // ------------------------------------------------------------------

    /// Parse `path` as the file of module `module` and walk its items.
    /// `decl` is the file and module label of the `mod` declaration (None for
    /// the crate root).
    fn walk_file(
        &mut self,
        t: usize,
        module: Vec<String>,
        path: &Path,
        cfg_unknown: Vec<String>,
        decl: Option<&str>,
    ) -> Result<(), ExtractError> {
        let rel = self.b.rel_path(path)?;
        let build = self.build_id(t);
        let text = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                self.b.incomplete(
                    &build,
                    UnknownReason::ExtractorError,
                    format!(
                        "{rel}: cannot read ({}){}",
                        e.kind(),
                        decl.map(|d| format!(", declared by {d}"))
                            .unwrap_or_default()
                    ),
                );
                return Ok(());
            }
        };
        let file = match syn::parse_file(&text) {
            Ok(f) => f,
            Err(e) => {
                let (l, _) = line_of(&e.span());
                self.b.incomplete(
                    &build,
                    UnknownReason::ExtractorError,
                    format!(
                        "{rel}: syn could not parse the file (line {l}: {e}); its items are missing"
                    ),
                );
                return Ok(());
            }
        };
        let crate_name = self.targets[t].crate_name.clone();
        // Inner `#![cfg(...)]` of the file applies to the whole module.
        let (tri, unk) = self.targets[t].cfg.eval_attrs(&file.attrs);
        if tri == Tri::False {
            let label = module_label(&crate_name, &module);
            self.b.cfg_disabled(&build, format!("mod {label}"));
            return Ok(());
        }
        let mut cfg_unknown = cfg_unknown;
        cfg_unknown.extend(unk);
        let dir = path.parent().unwrap_or(Path::new("")).to_path_buf();
        let is_mod_rs = module.is_empty()
            || path
                .file_name()
                .is_some_and(|n| n == "mod.rs" || n == "lib.rs" || n == "main.rs");
        let child_dir = if is_mod_rs {
            dir
        } else {
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            dir.join(stem)
        };
        self.walk_items(t, &module, &file.items, &rel, &child_dir, &cfg_unknown)
    }

    fn walk_items(
        &mut self,
        t: usize,
        module: &[String],
        items: &[Item],
        rel: &str,
        child_dir: &Path,
        cfg_unknown: &[String],
    ) -> Result<(), ExtractError> {
        let crate_name = self.targets[t].crate_name.clone();
        let build = self.build_id(t);
        let here = module_label(&crate_name, module);
        for item in items {
            let attrs = item_attrs(item);
            let (mut tri, unk) = self.targets[t].cfg.eval_attrs(attrs);
            if matches!(item, Item::Fn(_)) && is_test_fn(attrs) {
                tri = Tri::False; // `#[test]` functions exist only in test builds
            }
            if tri == Tri::False {
                self.b
                    .cfg_disabled(&build, disabled_label(item, &crate_name, module));
                continue;
            }
            let mut item_unknown = cfg_unknown.to_vec();
            item_unknown.extend(unk);
            let scope_key = (t, module.to_vec());
            match item {
                Item::Mod(m) => {
                    let name = m.ident.unraw().to_string();
                    self.scopes
                        .entry(scope_key)
                        .or_default()
                        .modules
                        .insert(name.clone());
                    let mut sub = module.to_vec();
                    sub.push(name.clone());
                    self.scopes.entry((t, sub.clone())).or_default();
                    if let Some((_, inner)) = &m.content {
                        self.walk_items(
                            t,
                            &sub,
                            inner,
                            rel,
                            &child_dir.join(&name),
                            &item_unknown,
                        )?;
                    } else if m.attrs.iter().any(|a| a.path().is_ident("path")) {
                        self.b.incomplete(
                            &build,
                            UnknownReason::NotAnalyzed,
                            format!(
                                "{rel}: module {} uses #[path], which the extractor does not follow; its items are missing",
                                module_label(&crate_name, &sub)
                            ),
                        );
                    } else {
                        let a = child_dir.join(format!("{name}.rs"));
                        let b = child_dir.join(&name).join("mod.rs");
                        let decl = format!("{rel} ({here})");
                        if a.is_file() {
                            self.walk_file(t, sub, &a, item_unknown, Some(&decl))?;
                        } else if b.is_file() {
                            self.walk_file(t, sub, &b, item_unknown, Some(&decl))?;
                        } else {
                            self.b.incomplete(
                                &build,
                                UnknownReason::ExtractorError,
                                format!(
                                    "{rel}: file of module {} not found ({name}.rs or {name}/mod.rs); its items are missing",
                                    module_label(&crate_name, &sub)
                                ),
                            );
                        }
                    }
                }
                Item::Struct(s) => {
                    self.define_type(t, module, &s.ident);
                    self.push(t, module, rel, item, item_unknown);
                }
                Item::Enum(e) => {
                    self.define_type(t, module, &e.ident);
                    self.push(t, module, rel, item, item_unknown);
                }
                Item::Union(u) => {
                    self.define_type(t, module, &u.ident);
                    self.push(t, module, rel, item, item_unknown);
                }
                Item::Type(ty) => {
                    self.define_type(t, module, &ty.ident);
                    self.push(t, module, rel, item, item_unknown);
                }
                Item::Fn(_) | Item::Impl(_) => self.push(t, module, rel, item, item_unknown),
                Item::Trait(tr) => {
                    let name = tr.ident.unraw().to_string();
                    let key = key_of(&crate_name, module, &name);
                    self.scopes
                        .entry(scope_key)
                        .or_default()
                        .traits
                        .insert(name, key.clone());
                    self.b.not_represented(
                        &build,
                        format!("trait {key} (trait definitions and their default methods are not nodes; Port classification is declared, E11-04)"),
                    );
                }
                Item::Use(u) => {
                    let mut names = Vec::new();
                    let mut globs = Vec::new();
                    flatten_use(&u.tree, &mut Vec::new(), &mut names, &mut globs);
                    let lead = u.leading_colon.is_some();
                    let scope = self.scopes.entry(scope_key).or_default();
                    for (alias, path) in names {
                        scope.uses.entry(alias).or_insert((lead, path));
                    }
                    for g in globs {
                        scope.globs.push((lead, g));
                    }
                }
                Item::Macro(m) => {
                    let name = compact(&m.mac.path.to_token_stream().to_string());
                    if let Some(id) = &m.ident {
                        self.b.not_represented(
                            &build,
                            format!("macro_rules! {} in {here}", id.unraw()),
                        );
                    } else if name == "include" || name.ends_with("::include") {
                        self.b.incomplete(
                            &build,
                            UnknownReason::GeneratedCode,
                            format!(
                                "{rel}: {name}!(..) in {here}; the included items are not analysed"
                            ),
                        );
                    } else {
                        self.b.incomplete(
                            &build,
                            UnknownReason::MacroExpansion,
                            format!("{rel}: item macro {name}! in {here} is not expanded; items it generates are missing"),
                        );
                    }
                }
                Item::ForeignMod(fm) => {
                    for fi in &fm.items {
                        let what = match fi {
                            syn::ForeignItem::Fn(f) => format!("fn {}", f.sig.ident.unraw()),
                            syn::ForeignItem::Static(s) => format!("static {}", s.ident.unraw()),
                            syn::ForeignItem::Type(ty) => format!("type {}", ty.ident.unraw()),
                            other => compact(&other.to_token_stream().to_string()),
                        };
                        self.b.gap(
                            &build,
                            UnknownReason::Ffi,
                            format!("{rel}: foreign item {what} in {here} (extern block; ABI nodes are E16-01)"),
                        );
                    }
                }
                Item::Const(c) => self.b.not_represented(
                    &build,
                    format!(
                        "const {}",
                        key_of(&crate_name, module, &c.ident.unraw().to_string())
                    ),
                ),
                Item::Static(s) => self.b.not_represented(
                    &build,
                    format!(
                        "static {}",
                        key_of(&crate_name, module, &s.ident.unraw().to_string())
                    ),
                ),
                Item::TraitAlias(a) => self.b.not_represented(
                    &build,
                    format!(
                        "trait alias {}",
                        key_of(&crate_name, module, &a.ident.unraw().to_string())
                    ),
                ),
                Item::ExternCrate(_) => {}
                other => {
                    self.b.incomplete(
                        &build,
                        UnknownReason::ExtractorError,
                        format!(
                            "{rel}: item not interpreted by syn in {here}: {}",
                            truncate(&compact(&other.to_token_stream().to_string()), 80)
                        ),
                    );
                }
            }
        }
        Ok(())
    }

    fn define_type(&mut self, t: usize, module: &[String], ident: &syn::Ident) {
        let name = ident.unraw().to_string();
        let key = key_of(&self.targets[t].crate_name, module, &name);
        self.scopes
            .entry((t, module.to_vec()))
            .or_default()
            .types
            .entry(name)
            .or_insert(key);
    }

    fn push(
        &mut self,
        t: usize,
        module: &[String],
        rel: &str,
        item: &Item,
        cfg_unknown: Vec<String>,
    ) {
        self.pending.push(Pending {
            target: t,
            module: module.to_vec(),
            file: rel.to_string(),
            item: item.clone(),
            cfg_unknown,
        });
    }

    // ------------------------------------------------------------------
    // Name resolution
    // ------------------------------------------------------------------

    fn resolve(&self, t: usize, module: &[String], lead: bool, segs: &[String], depth: u8) -> Res {
        if depth > 16 || segs.is_empty() {
            return Res::Unresolved;
        }
        let first = segs[0].as_str();
        let rest = &segs[1..];
        if lead {
            return self.resolve_crate(t, first, rest);
        }
        match first {
            "crate" => self.walk_abs(t, &[], rest, depth),
            "self" => self.walk_abs(t, module, rest, depth),
            "super" => {
                let mut m = module.to_vec();
                let mut r = segs;
                while r.first().is_some_and(|s| s == "super") {
                    if m.pop().is_none() {
                        return Res::Unresolved;
                    }
                    r = &r[1..];
                }
                self.walk_abs(t, &m, r, depth)
            }
            _ => match self.lookup(t, module, first, depth) {
                Some(Res::Module(t2, m2)) => self.walk_abs(t2, &m2, rest, depth),
                Some(r @ (Res::Type(_) | Res::Trait(_))) => {
                    if rest.is_empty() {
                        r
                    } else {
                        Res::Unresolved // associated item (`Type::Assoc`)
                    }
                }
                Some(other) => other,
                None => {
                    let r = self.resolve_crate(t, first, rest);
                    if r == Res::Unresolved && segs.len() == 1 && PRELUDE_TYPES.contains(&first) {
                        Res::Std
                    } else {
                        r
                    }
                }
            },
        }
    }

    /// A path whose first segment is a crate name.
    fn resolve_crate(&self, t: usize, first: &str, rest: &[String]) -> Res {
        if STD_CRATES.contains(&first) {
            return Res::Std;
        }
        match self.targets[t].crates.get(first) {
            Some(Some(lib)) => self.walk_abs(*lib, &[], rest, 0),
            Some(None) => Res::External(first.to_string()),
            None => Res::Unresolved,
        }
    }

    fn walk_abs(&self, t: usize, base: &[String], rest: &[String], depth: u8) -> Res {
        let mut cur = base.to_vec();
        for (i, seg) in rest.iter().enumerate() {
            let last = i + 1 == rest.len();
            match self.lookup(t, &cur, seg, depth + 1) {
                Some(Res::Module(t2, m2)) if t2 == t => {
                    if last {
                        return Res::Module(t2, m2);
                    }
                    cur = m2;
                }
                Some(Res::Module(t2, m2)) => {
                    return if last {
                        Res::Module(t2, m2)
                    } else {
                        self.walk_abs(t2, &m2, &rest[i + 1..], depth + 1)
                    };
                }
                Some(r @ (Res::Type(_) | Res::Trait(_))) if last => return r,
                Some(Res::Std) => return Res::Std,
                Some(Res::External(c)) => return Res::External(c),
                _ => return Res::Unresolved,
            }
        }
        Res::Module(t, cur)
    }

    fn lookup(&self, t: usize, module: &[String], name: &str, depth: u8) -> Option<Res> {
        if depth > 16 {
            return Some(Res::Unresolved);
        }
        let scope = self.scopes.get(&(t, module.to_vec()))?;
        if let Some(k) = scope.types.get(name) {
            return Some(Res::Type(k.clone()));
        }
        if let Some(k) = scope.traits.get(name) {
            return Some(Res::Trait(k.clone()));
        }
        if scope.modules.contains(name) {
            let mut m = module.to_vec();
            m.push(name.to_string());
            return Some(Res::Module(t, m));
        }
        if let Some((lead, path)) = scope.uses.get(name) {
            return Some(self.resolve(t, module, *lead, path, depth + 1));
        }
        for (lead, g) in &scope.globs {
            if let Res::Module(t2, m2) = self.resolve(t, module, *lead, g, depth + 1)
                && let Some(r) = self.lookup(t2, &m2, name, depth + 1)
            {
                return Some(r);
            }
        }
        None
    }

    fn resolve_ref(&self, ctx: &Ctx, lead: bool, segs: &[String], qself: bool) -> Res {
        if qself {
            return Res::Unresolved;
        }
        if !lead && let Some(first) = segs.first() {
            if first == "Self" {
                return match (&ctx.self_key, segs.len()) {
                    (Some(k), 1) => Res::Type(k.clone()),
                    _ => Res::Unresolved,
                };
            }
            if ctx.generics.contains(first) {
                return Res::Generic;
            }
        }
        self.resolve(ctx.target, ctx.module, lead, segs, 0)
    }

    // ------------------------------------------------------------------
    // Pass 2: build
    // ------------------------------------------------------------------

    /// Add `depends_on` edges from `from` to the local types used in `refs`,
    /// and report the paths that do not resolve.
    fn add_refs(&mut self, from: &str, refs: &TypeRefs, ctx: &Ctx, file: &str, line: i64) {
        let mut unresolved = BTreeSet::new();
        let mut external = BTreeSet::new();
        for (text, lead, segs, qself) in &refs.paths {
            match self.resolve_ref(ctx, *lead, segs, *qself) {
                Res::Type(k) => {
                    self.b.edge(
                        EdgeKind::DependsOn,
                        from,
                        &format!("type:{k}"),
                        "syn",
                        file,
                        line,
                    );
                }
                Res::Std | Res::Generic => {}
                Res::External(c) => {
                    external.insert(format!("{text} (crate {c})"));
                }
                Res::Trait(_) | Res::Module(..) | Res::Unresolved => {
                    unresolved.insert(text.clone());
                }
            }
        }
        if !unresolved.is_empty() {
            self.b.unknown_node(
                from,
                UnknownReason::PathUnresolved,
                format!(
                    "type paths not resolved from the syntax: {}",
                    unresolved.into_iter().collect::<Vec<_>>().join(", ")
                ),
            );
        }
        if !external.is_empty() {
            self.b.unknown_node(
                from,
                UnknownReason::ExternalReference,
                format!(
                    "types of crates outside the analysis: {}",
                    external.into_iter().collect::<Vec<_>>().join(", ")
                ),
            );
        }
        if !refs.macros.is_empty() {
            self.b.unknown_node(
                from,
                UnknownReason::MacroExpansion,
                format!("type macros not expanded: {}", refs.macros.join(", ")),
            );
        }
    }

    fn cfg_mark(&mut self, id: &str, cfg_unknown: &[String]) {
        if !cfg_unknown.is_empty() {
            self.b.unknown_node(
                id,
                UnknownReason::CfgFeatures,
                format!(
                    "exists only if {} holds; the extractor does not evaluate this predicate for the configuration",
                    cfg_unknown.join(" and ")
                ),
            );
        }
    }

    fn build(&mut self, p: &Pending) -> Result<(), ExtractError> {
        let t = p.target;
        let crate_name = self.targets[t].crate_name.clone();
        let build = self.build_id(t);
        match &p.item {
            Item::Struct(s) => {
                let key = key_of(&crate_name, &p.module, &s.ident.unraw().to_string());
                let mut g = BTreeSet::new();
                generic_names(&s.generics, &mut g);
                let id = format!("type:{key}");
                if self.type_node(&build, &id, &s.ident, "struct", &s.vis, &p.item, p)? {
                    let display = s.ident.unraw().to_string();
                    self.fields(&id, &key, &display, &s.fields, &g, p)?;
                }
            }
            Item::Union(u) => {
                let key = key_of(&crate_name, &p.module, &u.ident.unraw().to_string());
                let mut g = BTreeSet::new();
                generic_names(&u.generics, &mut g);
                let id = format!("type:{key}");
                if self.type_node(&build, &id, &u.ident, "union", &u.vis, &p.item, p)? {
                    let fields = Fields::Named(u.fields.clone());
                    let display = u.ident.unraw().to_string();
                    self.fields(&id, &key, &display, &fields, &g, p)?;
                }
            }
            Item::Enum(e) => {
                let key = key_of(&crate_name, &p.module, &e.ident.unraw().to_string());
                let mut g = BTreeSet::new();
                generic_names(&e.generics, &mut g);
                let id = format!("type:{key}");
                if !self.type_node(&build, &id, &e.ident, "enum", &e.vis, &p.item, p)? {
                    return Ok(());
                }
                for v in &e.variants {
                    let vname = v.ident.unraw().to_string();
                    let vkey = format!("{key}::{vname}");
                    let vid = format!("variant:{vkey}");
                    let (tri, unk) = self.targets[t].cfg.eval_attrs(&v.attrs);
                    if tri == Tri::False {
                        self.b.cfg_disabled(&build, vid);
                        continue;
                    }
                    let (l0, l1) = line_of(v);
                    let display = format!("{}::{vname}", e.ident.unraw());
                    if !self.b.node(
                        &id,
                        &vid,
                        NodeKind::Variant,
                        &display,
                        fingerprint_of(v),
                        &p.file,
                        (l0, l1),
                        BTreeMap::new(),
                    )? {
                        continue;
                    }
                    self.b
                        .edge(EdgeKind::Contains, &id, &vid, "syn", &p.file, l0);
                    self.cfg_mark(&vid, &unk);
                    self.fields(&vid, &vkey, &display, &v.fields, &g, p)?;
                }
            }
            Item::Type(ty) => {
                let key = key_of(&crate_name, &p.module, &ty.ident.unraw().to_string());
                let id = format!("type:{key}");
                if self.type_node(&build, &id, &ty.ident, "type_alias", &ty.vis, &p.item, p)? {
                    let mut g = BTreeSet::new();
                    generic_names(&ty.generics, &mut g);
                    let mut refs = TypeRefs::default();
                    refs.visit_type(&ty.ty);
                    let ctx = Ctx {
                        target: t,
                        module: &p.module,
                        generics: g,
                        self_key: None,
                    };
                    let (l0, _) = line_of(&ty.ident);
                    self.add_refs(&id, &refs, &ctx, &p.file, l0);
                }
            }
            Item::Fn(f) => {
                let name = f.sig.ident.unraw().to_string();
                let id = format!("fn:{}", key_of(&crate_name, &p.module, &name));
                let mut attrs = BTreeMap::from([
                    ("item_kind".to_string(), AttrValue::Str("fn".into())),
                    ("visibility".to_string(), AttrValue::Str(visibility(&f.vis))),
                ]);
                if let Some(abi) = &f.sig.abi {
                    attrs.insert("abi".into(), AttrValue::Str(abi_name(abi)));
                }
                let (l0, l1) = line_of(&p.item);
                if !self.b.node(
                    &build,
                    &id,
                    NodeKind::Function,
                    &name,
                    fingerprint_of(f),
                    &p.file,
                    (line_of(&f.sig.ident).0, l1),
                    attrs,
                )? {
                    return Ok(());
                }
                self.b
                    .edge(EdgeKind::Contains, &build, &id, "syn", &p.file, l0);
                self.function_common(
                    &id,
                    &f.sig,
                    None,
                    t,
                    &p.module,
                    None,
                    &p.file,
                    &p.cfg_unknown,
                );
            }
            Item::Impl(i) => self.impl_block(i, p)?,
            _ => {}
        }
        Ok(())
    }

    /// Add a DomainType node contained by the BuildTarget. Returns false when
    /// the node was not added (duplicate or invalid ID, already reported).
    #[allow(clippy::too_many_arguments)]
    fn type_node(
        &mut self,
        build: &str,
        id: &str,
        ident: &syn::Ident,
        kind: &str,
        vis: &Visibility,
        item: &Item,
        p: &Pending,
    ) -> Result<bool, ExtractError> {
        let (_, l1) = line_of(item);
        let (l0, _) = line_of(ident);
        let attrs = BTreeMap::from([
            ("item_kind".to_string(), AttrValue::Str(kind.into())),
            ("visibility".to_string(), AttrValue::Str(visibility(vis))),
        ]);
        let added = self.b.node(
            build,
            id,
            NodeKind::DomainType,
            &ident.unraw().to_string(),
            fingerprint_of(item),
            &p.file,
            (l0, l1),
            attrs,
        )?;
        if added {
            self.b
                .edge(EdgeKind::Contains, build, id, "syn", &p.file, l0);
            self.cfg_mark(id, &p.cfg_unknown);
        }
        Ok(added)
    }

    /// Field nodes of a struct, union or variant. `parent_key` is the key of
    /// the parent node and `display_parent` its display name.
    #[allow(clippy::too_many_arguments)]
    fn fields(
        &mut self,
        parent: &str,
        parent_key: &str,
        display_parent: &str,
        fields: &Fields,
        generics: &BTreeSet<String>,
        p: &Pending,
    ) -> Result<(), ExtractError> {
        let t = p.target;
        let module = &p.module;
        let build = self.build_id(t);
        for (idx, f) in fields.iter().enumerate() {
            let fname = f
                .ident
                .as_ref()
                .map(|i| i.unraw().to_string())
                .unwrap_or_else(|| idx.to_string());
            let fid = format!("field:{parent_key}::{fname}");
            let (tri, unk) = self.targets[t].cfg.eval_attrs(&f.attrs);
            if tri == Tri::False {
                self.b.cfg_disabled(&build, fid);
                continue;
            }
            let (l0, l1) = line_of(f);
            let attrs =
                BTreeMap::from([("visibility".to_string(), AttrValue::Str(visibility(&f.vis)))]);
            if !self.b.node(
                parent,
                &fid,
                NodeKind::Field,
                &format!("{display_parent}::{fname}"),
                fingerprint_of(f),
                &p.file,
                (l0, l1),
                attrs,
            )? {
                continue;
            }
            self.b
                .edge(EdgeKind::Contains, parent, &fid, "syn", &p.file, l0);
            self.cfg_mark(&fid, &unk);
            let mut refs = TypeRefs::default();
            refs.visit_type(&f.ty);
            let ctx = Ctx {
                target: t,
                module,
                generics: generics.clone(),
                self_key: None,
            };
            self.add_refs(&fid, &refs, &ctx, &p.file, l0);
        }
        Ok(())
    }

    /// Signature references and the not-analysed body of a function node.
    #[allow(clippy::too_many_arguments)]
    fn function_common(
        &mut self,
        id: &str,
        sig: &syn::Signature,
        impl_generics: Option<&syn::Generics>,
        t: usize,
        module: &[String],
        self_key: Option<String>,
        file: &str,
        cfg_unknown: &[String],
    ) {
        let build = self.build_id(t);
        // A cfg the extractor cannot evaluate is the more specific reason.
        self.cfg_mark(id, cfg_unknown);
        // Bodies are never analysed; the BuildTarget-level note covers this.
        self.b
            .unknown_node(id, UnknownReason::NotAnalyzed, String::new());
        self.b.function_body_note(&build);
        let mut g = BTreeSet::new();
        if let Some(ig) = impl_generics {
            generic_names(ig, &mut g);
        }
        generic_names(&sig.generics, &mut g);
        let mut refs = TypeRefs::default();
        for arg in &sig.inputs {
            match arg {
                syn::FnArg::Typed(pt) => refs.visit_type(&pt.ty),
                syn::FnArg::Receiver(r) => refs.visit_receiver(r),
            }
        }
        if let syn::ReturnType::Type(_, ty) = &sig.output {
            refs.visit_type(ty);
        }
        let ctx = Ctx {
            target: t,
            module,
            generics: g,
            self_key,
        };
        let (l0, _) = line_of(&sig.ident);
        self.add_refs(id, &refs, &ctx, file, l0);
    }

    fn impl_block(&mut self, i: &syn::ItemImpl, p: &Pending) -> Result<(), ExtractError> {
        let t = p.target;
        let crate_name = self.targets[t].crate_name.clone();
        let build = self.build_id(t);
        let here = module_label(&crate_name, &p.module);
        let mut g = BTreeSet::new();
        generic_names(&i.generics, &mut g);
        let ctx = Ctx {
            target: t,
            module: &p.module,
            generics: g,
            self_key: None,
        };
        let self_text = compact(&i.self_ty.to_token_stream().to_string());
        let trait_text = i
            .trait_
            .as_ref()
            .map(|(path, _)| compact(&path.to_token_stream().to_string()));
        let label = match &trait_text {
            Some(tr) => format!("impl {tr} for {self_text}"),
            None => format!("impl {self_text}"),
        };
        let owner = match &*i.self_ty {
            syn::Type::Path(tp) => self.resolve_ref(
                &ctx,
                tp.path.leading_colon.is_some(),
                &path_segments(&tp.path),
                tp.qself.is_some(),
            ),
            _ => Res::Unresolved,
        };
        let owner_key = match owner {
            Res::Type(k) => k,
            Res::External(c) => {
                self.b.incomplete(
                    &build,
                    UnknownReason::ExternalReference,
                    format!("{}: {label} in {here}: self type belongs to crate {c}; its methods are not represented", p.file),
                );
                return Ok(());
            }
            Res::Std => {
                self.b.incomplete(
                    &build,
                    UnknownReason::ExternalReference,
                    format!("{}: {label} in {here}: self type is a standard/primitive type; its methods are not represented", p.file),
                );
                return Ok(());
            }
            _ => {
                self.b.incomplete(
                    &build,
                    UnknownReason::PathUnresolved,
                    format!("{}: {label} in {here}: self type not resolved to a local type from the syntax; its methods are not represented", p.file),
                );
                return Ok(());
            }
        };
        let owner_id = format!("type:{owner_key}");
        // `{trait path}` part of the method key: the local key of a local
        // trait, else the path as written without generic arguments.
        let trait_key = i.trait_.as_ref().map(|(path, _)| {
            match self.resolve_ref(
                &ctx,
                path.leading_colon.is_some(),
                &path_segments(path),
                false,
            ) {
                Res::Trait(k) => k,
                _ => path_segments(path).join("::"),
            }
        });
        for it in &i.items {
            match it {
                ImplItem::Fn(f) => {
                    let name = f.sig.ident.unraw().to_string();
                    let (id, kind) = match &trait_key {
                        Some(tk) => (format!("fn:{owner_key}::{{{tk}}}::{name}"), "trait_method"),
                        None => (format!("fn:{owner_key}::{name}"), "method"),
                    };
                    let (tri, unk) = self.targets[t].cfg.eval_attrs(&f.attrs);
                    if tri == Tri::False || is_test_fn(&f.attrs) {
                        self.b.cfg_disabled(&build, id);
                        continue;
                    }
                    let mut attrs =
                        BTreeMap::from([("item_kind".to_string(), AttrValue::Str(kind.into()))]);
                    if trait_key.is_none() {
                        attrs.insert("visibility".into(), AttrValue::Str(visibility(&f.vis)));
                    }
                    if let Some(abi) = &f.sig.abi {
                        attrs.insert("abi".into(), AttrValue::Str(abi_name(abi)));
                    }
                    let owner_name = owner_key.rsplit("::").next().unwrap_or("");
                    let (l0, l1) = (line_of(&f.sig.ident).0, line_of(f).1);
                    if !self.b.node(
                        &owner_id,
                        &id,
                        NodeKind::Function,
                        &format!("{owner_name}::{name}"),
                        fingerprint_of(f),
                        &p.file,
                        (l0, l1),
                        attrs,
                    )? {
                        continue;
                    }
                    self.b
                        .edge(EdgeKind::Contains, &owner_id, &id, "syn", &p.file, l0);
                    let mut cfg_unknown = p.cfg_unknown.clone();
                    cfg_unknown.extend(unk);
                    self.function_common(
                        &id,
                        &f.sig,
                        Some(&i.generics),
                        t,
                        &p.module,
                        Some(owner_key.clone()),
                        &p.file,
                        &cfg_unknown,
                    );
                }
                ImplItem::Const(c) => self.b.not_represented(
                    &build,
                    format!("associated const {owner_key}::{} ({label})", c.ident.unraw()),
                ),
                ImplItem::Type(ty) => self.b.not_represented(
                    &build,
                    format!("associated type {owner_key}::{} ({label})", ty.ident.unraw()),
                ),
                ImplItem::Macro(m) => self.b.unknown_node(
                    &owner_id,
                    UnknownReason::MacroExpansion,
                    format!(
                        "{}: macro {}! in {label} is not expanded; methods it generates are missing",
                        p.file,
                        compact(&m.mac.path.to_token_stream().to_string())
                    ),
                ),
                other => self.b.unknown_node(
                    &owner_id,
                    UnknownReason::ExtractorError,
                    format!(
                        "{}: impl item not interpreted by syn in {label}: {}",
                        p.file,
                        truncate(&compact(&other.to_token_stream().to_string()), 80)
                    ),
                ),
            }
        }
        Ok(())
    }
}

fn abi_name(abi: &syn::Abi) -> String {
    abi.name
        .as_ref()
        .map(|n| n.value())
        .unwrap_or_else(|| "C".into())
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(n).collect();
        t.push_str("...");
        t
    }
}

/// Label of an item excluded by `#[cfg]` for the BuildTarget attribute
/// `cfg_disabled_items`.
fn disabled_label(item: &Item, crate_name: &str, module: &[String]) -> String {
    let k = |id: &syn::Ident| key_of(crate_name, module, &id.unraw().to_string());
    match item {
        Item::Struct(s) => format!("type:{}", k(&s.ident)),
        Item::Enum(e) => format!("type:{}", k(&e.ident)),
        Item::Union(u) => format!("type:{}", k(&u.ident)),
        Item::Type(t) => format!("type:{}", k(&t.ident)),
        Item::Fn(f) => format!("fn:{}", k(&f.sig.ident)),
        Item::Mod(m) => format!("mod {}", k(&m.ident)),
        Item::Trait(t) => format!("trait {}", k(&t.ident)),
        Item::Const(c) => format!("const {}", k(&c.ident)),
        Item::Static(s) => format!("static {}", k(&s.ident)),
        Item::Impl(i) => format!(
            "impl {}{} in {}",
            i.trait_
                .as_ref()
                .map(|(p, _)| format!("{} for ", compact(&p.to_token_stream().to_string())))
                .unwrap_or_default(),
            compact(&i.self_ty.to_token_stream().to_string()),
            module_label(crate_name, module)
        ),
        other => format!(
            "item {} in {}",
            truncate(&compact(&other.to_token_stream().to_string()), 40),
            module_label(crate_name, module)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fp(src: &str) -> String {
        let item: Item = syn::parse_str(src).unwrap();
        fingerprint_of(&item)
    }

    #[test]
    fn fingerprint_ignores_comments_docs_and_formatting() {
        let a = fp("pub struct S { a: u8 }");
        assert_eq!(
            a,
            fp("/// doc\npub struct S {\n    // comment\n    a: u8,\n}")
        );
        assert_eq!(a, fp("#[doc = \"x\"] pub struct S { /** inner */ a : u8 }"));
        assert_ne!(a, fp("pub struct S { a: u16 }"));
        assert_ne!(a, fp("#[derive(Clone)] pub struct S { a: u8 }"));
        assert_ne!(a, fp("pub(crate) struct S { a: u8 }"));
        // `(u8,)` is a tuple, `(u8)` is not: that comma is kept.
        assert_ne!(fp("type T = (u8,);"), fp("type T = (u8);"));
        assert_eq!(fp("type T = (u8, u16,);"), fp("type T = (u8, u16);"));
    }

    #[test]
    fn use_trees_are_flattened() {
        let u: syn::ItemUse = syn::parse_str("use a::{b, c as d, e::{self, *}, f as _};").unwrap();
        let (mut names, mut globs) = (Vec::new(), Vec::new());
        flatten_use(&u.tree, &mut Vec::new(), &mut names, &mut globs);
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(
            names,
            vec![
                ("b".to_string(), s(&["a", "b"])),
                ("d".to_string(), s(&["a", "c"])),
                ("e".to_string(), s(&["a", "e"])),
            ]
        );
        assert_eq!(globs, vec![s(&["a", "e"])]);
    }

    #[test]
    fn compact_keeps_spaces_between_words_only() {
        assert_eq!(
            compact("< Holder as Port > :: Out"),
            "<Holder as Port>::Out"
        );
        assert_eq!(
            compact("cfg (target_os = \"a b\")"),
            "cfg(target_os=\"a b\")"
        );
    }
}
