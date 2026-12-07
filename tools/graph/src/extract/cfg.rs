//! Limited, three-valued evaluation of `#[cfg(...)]` predicates against one
//! analysis configuration (E11-07; ADR-0011 left the multi-configuration rule
//! to this issue, decided in `tools/graph/README.md` §9).
//!
//! - `feature = "x"` is true when `x` is in the enabled feature set of the
//!   package (the closure computed from `cargo metadata`).
//! - `test`, `doc`, `doctest`, `miri` are false: the graph describes a normal
//!   (non-test) build of the configuration.
//! - `debug_assertions` follows the profile (`dev`/`test` true, `release`/`bench`
//!   false, other profiles unknown).
//! - Names and key-value pairs set by the compiler for the target (`unix`,
//!   `target_os = ...`, `panic = ...`, ...) are **unknown**: the extractor does
//!   not derive them from the target triple.
//! - Everything else is true exactly when listed in the configuration's `cfg`
//!   (`name` or `key="value"`), false otherwise.
//! - `all`, `any`, `not` use Kleene logic; `true`/`false` literals are supported.
//!
//! A predicate that cannot be parsed is unknown, never true or false.

use std::collections::BTreeSet;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use syn::Attribute;

/// Result of evaluating a predicate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tri {
    True,
    False,
    Unknown,
}

impl Tri {
    fn and(self, o: Tri) -> Tri {
        match (self, o) {
            (Tri::False, _) | (_, Tri::False) => Tri::False,
            (Tri::True, Tri::True) => Tri::True,
            _ => Tri::Unknown,
        }
    }

    fn or(self, o: Tri) -> Tri {
        match (self, o) {
            (Tri::True, _) | (_, Tri::True) => Tri::True,
            (Tri::False, Tri::False) => Tri::False,
            _ => Tri::Unknown,
        }
    }

    fn not(self) -> Tri {
        match self {
            Tri::True => Tri::False,
            Tri::False => Tri::True,
            Tri::Unknown => Tri::Unknown,
        }
    }
}

/// Configuration facts used by the evaluator.
#[derive(Debug, Clone)]
pub struct CfgEnv {
    /// Enabled features of the package being analysed.
    pub features: BTreeSet<String>,
    /// Extra cfgs of the configuration: `name` or `key="value"`.
    pub cfg: BTreeSet<String>,
    /// Cargo profile name.
    pub profile: String,
}

/// cfg names set by the compiler from the target or the session. The
/// extractor does not evaluate them (they are reported as unknown).
const COMPILER_NAMES: [&str; 8] = [
    "unix",
    "windows",
    "overflow_checks",
    "proc_macro",
    "ub_checks",
    "contract_checks",
    "emscripten_wasm_eh",
    "fmt_debug",
];

const COMPILER_KEYS: [&str; 14] = [
    "target_arch",
    "target_os",
    "target_family",
    "target_env",
    "target_abi",
    "target_vendor",
    "target_endian",
    "target_pointer_width",
    "target_has_atomic",
    "target_feature",
    "panic",
    "relocation_model",
    "sanitize",
    "fmt_debug",
];

impl CfgEnv {
    fn name(&self, n: &str) -> Tri {
        match n {
            "test" | "doc" | "doctest" | "miri" => Tri::False,
            "debug_assertions" => match self.profile.as_str() {
                "dev" | "test" => Tri::True,
                "release" | "bench" => Tri::False,
                _ => Tri::Unknown,
            },
            _ if COMPILER_NAMES.contains(&n) || n.starts_with("target_") => Tri::Unknown,
            _ if self.cfg.contains(n) => Tri::True,
            _ => Tri::False,
        }
    }

    fn key_value(&self, k: &str, v: &str) -> Tri {
        if k == "feature" {
            return if self.features.contains(v) {
                Tri::True
            } else {
                Tri::False
            };
        }
        if COMPILER_KEYS.contains(&k) || k.starts_with("target_") {
            return Tri::Unknown;
        }
        if self.cfg.contains(&format!("{k}=\"{v}\"")) {
            Tri::True
        } else {
            Tri::False
        }
    }

    /// Evaluate the predicate tokens inside `cfg( ... )`.
    pub fn eval_tokens(&self, ts: TokenStream) -> Tri {
        let trees: Vec<TokenTree> = ts.into_iter().collect();
        let preds = split_commas(&trees);
        if preds.len() != 1 {
            return Tri::Unknown;
        }
        self.eval_pred(preds[0])
    }

    fn eval_pred(&self, p: &[TokenTree]) -> Tri {
        match p {
            [TokenTree::Ident(i)] => {
                let s = i.to_string();
                match s.as_str() {
                    "true" => Tri::True,
                    "false" => Tri::False,
                    _ => self.name(&s),
                }
            }
            [
                TokenTree::Ident(k),
                TokenTree::Punct(eq),
                TokenTree::Literal(l),
            ] if eq.as_char() == '=' => match str_literal(l) {
                Some(v) => self.key_value(&k.to_string(), &v),
                None => Tri::Unknown,
            },
            [TokenTree::Ident(op), TokenTree::Group(g)]
                if g.delimiter() == Delimiter::Parenthesis =>
            {
                let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                let args = split_commas(&inner);
                match op.to_string().as_str() {
                    "all" => args
                        .iter()
                        .fold(Tri::True, |acc, a| acc.and(self.eval_pred(a))),
                    "any" => args
                        .iter()
                        .fold(Tri::False, |acc, a| acc.or(self.eval_pred(a))),
                    "not" if args.len() == 1 => self.eval_pred(args[0]).not(),
                    _ => Tri::Unknown,
                }
            }
            _ => Tri::Unknown,
        }
    }

    /// Combined value of every `#[cfg]` attribute in `attrs` (all must hold),
    /// with the text of the unknown predicates for reporting.
    pub fn eval_attrs(&self, attrs: &[Attribute]) -> (Tri, Vec<String>) {
        let mut acc = Tri::True;
        let mut unknown = Vec::new();
        for a in attrs.iter().filter(|a| a.path().is_ident("cfg")) {
            let v = match &a.meta {
                syn::Meta::List(l) => self.eval_tokens(l.tokens.clone()),
                _ => Tri::Unknown,
            };
            if v == Tri::Unknown {
                unknown.push(compact(&a.meta.to_token_stream().to_string()));
            }
            acc = acc.and(v);
        }
        (acc, unknown)
    }
}

/// Split a token list on top-level commas, dropping a trailing empty part.
fn split_commas(trees: &[TokenTree]) -> Vec<&[TokenTree]> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, t) in trees.iter().enumerate() {
        if let TokenTree::Punct(p) = t
            && p.as_char() == ','
        {
            out.push(&trees[start..i]);
            start = i + 1;
        }
    }
    if start < trees.len() {
        out.push(&trees[start..]);
    }
    out
}

/// Value of a plain string literal (`"x"`), or `None` for anything else.
fn str_literal(l: &proc_macro2::Literal) -> Option<String> {
    let lit: syn::LitStr = syn::parse2(TokenTree::Literal(l.clone()).into()).ok()?;
    Some(lit.value())
}

/// Token text without the spaces that the token printer inserts, for messages
/// (`cfg (target_os = "none")` -> `cfg(target_os="none")`).
pub fn compact(s: &str) -> String {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '\'');
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut in_str = false;
    for (i, &c) in chars.iter().enumerate() {
        if c == '"' {
            in_str = !in_str;
        }
        // Keep a space only between two word characters (`Holder as Port`).
        if c == ' ' && !in_str && !(word(out.chars().last()) && word(chars.get(i + 1).copied())) {
            continue;
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env() -> CfgEnv {
        CfgEnv {
            features: ["a".to_string()].into(),
            cfg: ["kani".to_string(), "mode=\"x\"".to_string()].into(),
            profile: "dev".into(),
        }
    }

    fn ev(s: &str) -> Tri {
        env().eval_tokens(s.parse().unwrap())
    }

    #[test]
    fn features_and_combinators() {
        assert_eq!(ev(r#"feature = "a""#), Tri::True);
        assert_eq!(ev(r#"feature = "b""#), Tri::False);
        assert_eq!(ev(r#"not(feature = "b")"#), Tri::True);
        assert_eq!(ev(r#"all(feature = "a", not(test))"#), Tri::True);
        assert_eq!(ev(r#"any(feature = "b", test)"#), Tri::False);
    }

    #[test]
    fn compiler_cfgs_are_unknown() {
        assert_eq!(ev(r#"target_os = "none""#), Tri::Unknown);
        assert_eq!(ev("unix"), Tri::Unknown);
        assert_eq!(ev(r#"all(feature = "a", unix)"#), Tri::Unknown);
        assert_eq!(ev(r#"all(feature = "b", unix)"#), Tri::False);
        assert_eq!(ev(r#"any(feature = "a", unix)"#), Tri::True);
        assert_eq!(ev(r#"not(unix)"#), Tri::Unknown);
    }

    #[test]
    fn declared_cfgs_and_profile() {
        assert_eq!(ev("kani"), Tri::True);
        assert_eq!(ev("loom"), Tri::False);
        assert_eq!(ev(r#"mode = "x""#), Tri::True);
        assert_eq!(ev(r#"mode = "y""#), Tri::False);
        assert_eq!(ev("debug_assertions"), Tri::True);
        assert_eq!(ev("true"), Tri::True);
        assert_eq!(ev("false"), Tri::False);
    }

    #[test]
    fn malformed_is_unknown() {
        assert_eq!(ev("feature ="), Tri::Unknown);
        assert_eq!(ev("a, b"), Tri::Unknown);
        assert_eq!(ev("not(a, b)"), Tri::Unknown);
        assert_eq!(ev("weird(a)"), Tri::Unknown);
    }
}
