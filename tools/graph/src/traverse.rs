//! Forward/reverse index and traversal utilities (`docs/architecture/graph.md` §4, §6).
//!
//! The graph is directed and may contain cycles (self-loops on `depends_on`,
//! mutual recursion, type/field cycles). Every traversal here keeps a visited
//! set and is iterative, so it terminates on cyclic graphs and expands each node
//! at most once. Path enumeration is limited to simple paths (no node twice on a
//! path) and to a caller-given maximum number of paths.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::model::{Document, Edge, Node};

/// Direction of a traversal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Follow edges from `from` to `to` (what this element depends on).
    Forward,
    /// Follow edges from `to` back to `from` (who depends on this element).
    /// Uses the reverse index.
    Reverse,
}

/// Index over a document: node lookup, outgoing edges and incoming edges
/// (reverse index). Lists are in canonical edge order when the document is
/// normalized, and in document order otherwise; either way they do not depend
/// on hash iteration order.
#[derive(Debug)]
pub struct GraphIndex<'a> {
    doc: &'a Document,
    nodes: BTreeMap<&'a str, &'a Node>,
    outgoing: BTreeMap<&'a str, Vec<&'a Edge>>,
    incoming: BTreeMap<&'a str, Vec<&'a Edge>>,
}

impl<'a> GraphIndex<'a> {
    pub fn new(doc: &'a Document) -> Self {
        let mut nodes = BTreeMap::new();
        for n in &doc.nodes {
            nodes.entry(n.id.as_str()).or_insert(n);
        }
        let mut outgoing: BTreeMap<&str, Vec<&Edge>> = BTreeMap::new();
        let mut incoming: BTreeMap<&str, Vec<&Edge>> = BTreeMap::new();
        for e in &doc.edges {
            outgoing.entry(&e.from).or_default().push(e);
            incoming.entry(&e.to).or_default().push(e);
        }
        GraphIndex {
            doc,
            nodes,
            outgoing,
            incoming,
        }
    }

    pub fn document(&self) -> &'a Document {
        self.doc
    }

    /// The node with this ID (the first one if IDs are duplicated).
    pub fn node(&self, id: &str) -> Option<&'a Node> {
        self.nodes.get(id).copied()
    }

    /// Edges whose `from` is `id`.
    pub fn outgoing(&self, id: &str) -> &[&'a Edge] {
        self.outgoing.get(id).map_or(&[], Vec::as_slice)
    }

    /// Edges whose `to` is `id` (reverse index).
    pub fn incoming(&self, id: &str) -> &[&'a Edge] {
        self.incoming.get(id).map_or(&[], Vec::as_slice)
    }

    /// Edges leaving `id` in the given direction, with the node at the other end.
    pub fn neighbors(&self, id: &str, dir: Direction) -> impl Iterator<Item = (&'a Edge, &'a str)> {
        let (edges, forward) = match dir {
            Direction::Forward => (self.outgoing(id), true),
            Direction::Reverse => (self.incoming(id), false),
        };
        edges.iter().map(move |e| {
            let other = if forward {
                e.to.as_str()
            } else {
                e.from.as_str()
            };
            (*e, other)
        })
    }

    /// All nodes reachable from `starts` (the starts included) following the
    /// edges accepted by `follow`. Breadth-first with a visited set.
    pub fn reachable<F>(&self, starts: &[&str], dir: Direction, follow: F) -> BTreeSet<&'a str>
    where
        F: Fn(&Edge) -> bool,
    {
        let mut visited: BTreeSet<&'a str> = BTreeSet::new();
        let mut queue: VecDeque<&'a str> = VecDeque::new();
        // IDs that are neither nodes nor edge endpoints are ignored. Edge
        // endpoints without a node (invalid graphs) are still traversed.
        for id in starts.iter().filter_map(|s| self.intern(s)) {
            if visited.insert(id) {
                queue.push_back(id);
            }
        }
        while let Some(cur) = queue.pop_front() {
            for (e, next) in self.neighbors(cur, dir) {
                if follow(e) && visited.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        visited
    }

    /// One shortest path (fewest edges) from `start` to `goal`, as the list of
    /// edges in traversal order. Ties are broken by edge order, so the result is
    /// deterministic. `Some(vec![])` when `start == goal`; `None` when `goal` is
    /// unreachable or `start` is not in the graph.
    pub fn shortest_path<F>(
        &self,
        start: &str,
        goal: &str,
        dir: Direction,
        follow: F,
    ) -> Option<Vec<&'a Edge>>
    where
        F: Fn(&Edge) -> bool,
    {
        let start = self.intern(start)?;
        if start == goal {
            return Some(Vec::new());
        }
        let mut prev: BTreeMap<&'a str, &'a Edge> = BTreeMap::new();
        let mut visited: BTreeSet<&'a str> = BTreeSet::from([start]);
        let mut queue = VecDeque::from([start]);
        while let Some(cur) = queue.pop_front() {
            for (e, next) in self.neighbors(cur, dir) {
                if !follow(e) || !visited.insert(next) {
                    continue;
                }
                prev.insert(next, e);
                if next == goal {
                    let mut path = Vec::new();
                    let mut at = next;
                    while at != start {
                        let e = prev[at];
                        path.push(e);
                        at = match dir {
                            Direction::Forward => e.from.as_str(),
                            Direction::Reverse => e.to.as_str(),
                        };
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(next);
            }
        }
        None
    }

    /// Simple paths (no node visited twice on a path) from `start` to `goal`,
    /// at most `max_paths` of them, in depth-first order of the edge lists.
    /// Iterative; the on-path set guarantees termination on cyclic graphs.
    pub fn simple_paths<F>(
        &self,
        start: &str,
        goal: &str,
        dir: Direction,
        follow: F,
        max_paths: usize,
    ) -> Vec<Vec<&'a Edge>>
    where
        F: Fn(&Edge) -> bool,
    {
        let mut found = Vec::new();
        if max_paths == 0 {
            return found;
        }
        let Some(start) = self.intern(start) else {
            return found;
        };
        if start == goal {
            found.push(Vec::new());
            return found;
        }
        let mut on_path: BTreeSet<&'a str> = BTreeSet::from([start]);
        let mut path: Vec<&'a Edge> = Vec::new();
        // Stack of (node, candidate edges, next candidate position).
        type Frame<'b> = (&'b str, Vec<(&'b Edge, &'b str)>, usize);
        let mut stack: Vec<Frame<'a>> = vec![(start, self.neighbors(start, dir).collect(), 0)];
        while let Some((_, cands, pos)) = stack.last_mut() {
            let Some(&(e, next)) = cands.get(*pos) else {
                let (node, _, _) = stack.pop().expect("non-empty stack");
                on_path.remove(node);
                path.pop();
                continue;
            };
            *pos += 1;
            if !follow(e) || on_path.contains(next) {
                continue;
            }
            if next == goal {
                let mut p = path.clone();
                p.push(e);
                found.push(p);
                if found.len() >= max_paths {
                    break;
                }
                continue;
            }
            on_path.insert(next);
            path.push(e);
            stack.push((next, self.neighbors(next, dir).collect(), 0));
        }
        found
    }

    /// The document-owned copy of `id`, if `id` is a node or an edge endpoint.
    fn intern(&self, id: &str) -> Option<&'a str> {
        self.nodes
            .get_key_value(id)
            .map(|(k, _)| *k)
            .or_else(|| self.outgoing.get_key_value(id).map(|(k, _)| *k))
            .or_else(|| self.incoming.get_key_value(id).map(|(k, _)| *k))
    }
}

/// One cycle in an adjacency map, or `None`. Iterative depth-first search with
/// three colours (visited set); roots and successors are visited in sorted
/// order so the reported cycle is deterministic.
pub fn find_cycle<'a>(adjacency: &BTreeMap<&'a str, Vec<&'a str>>) -> Option<Vec<&'a str>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Color {
        Grey,
        Black,
    }
    let mut color: BTreeMap<&str, Color> = BTreeMap::new();
    let sorted = |n: &str| -> Vec<&'a str> {
        let mut v = adjacency.get(n).cloned().unwrap_or_default();
        v.sort();
        v
    };
    for &root in adjacency.keys() {
        if color.contains_key(root) {
            continue;
        }
        let mut stack: Vec<(&str, Vec<&str>, usize)> = vec![(root, sorted(root), 0)];
        let mut path = vec![root];
        color.insert(root, Color::Grey);
        while let Some((node, succ, pos)) = stack.last_mut() {
            let Some(&next) = succ.get(*pos) else {
                color.insert(node, Color::Black);
                stack.pop();
                path.pop();
                continue;
            };
            *pos += 1;
            match color.get(next) {
                Some(Color::Grey) => {
                    let at = path.iter().position(|&p| p == next).unwrap_or(0);
                    let mut cycle = path[at..].to_vec();
                    cycle.push(next);
                    return Some(cycle);
                }
                Some(Color::Black) => {}
                None => {
                    color.insert(next, Color::Grey);
                    stack.push((next, sorted(next), 0));
                    path.push(next);
                }
            }
        }
    }
    None
}
