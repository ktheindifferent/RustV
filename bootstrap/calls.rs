// SPDX-License-Identifier: GPL-3.0-only
//! Select direct awaits for small, bounded call trees across source files.
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Body {
    pub size: u64,
    pub callees: Vec<u64>,
    pub scalar: bool,
}

#[cfg(rv_scanner)]
pub(super) use super::scanner::{call_body, direct_calls};

// A size of zero keeps the indirection. Charge each use separately to
// bound branching as well as depth, even on a dense acyclic graph.
#[cfg(not(rv_scanner))]
pub(super) fn direct_calls(bodies: Vec<Body>) -> Vec<(u64, bool)> {
    let mut costs = vec![(0, false); bodies.len()];
    for _ in 0..4 {
        costs = bodies
            .iter()
            .map(|body| {
                if body.size == 0 || body.size > 256 {
                    return (0, false);
                }
                let mut cost = body.size;
                let mut scalar = body.scalar;
                for &callee in &body.callees {
                    if callee >= costs.len() as u64 {
                        return (0, false);
                    }
                    let (child, immediate) = costs[callee as usize];
                    scalar &= immediate;
                    if child == 0 || child > 256 - cost {
                        return (0, false);
                    }
                    cost += child;
                }
                (cost, cost != 0 && scalar)
            })
            .collect();
    }
    costs
}

// Summarize only forms whose calls we can resolve unambiguously. The
// declaration pass has already bound local module names. Never assume a
// builtin is pure by spelling, since user declarations can shadow it.
pub(super) fn body(
    files: &[Arc<Vec<String>>],
    start: Option<(usize, usize)>,
    names: &HashMap<&str, u64>,
    scalar: bool,
) -> Body {
    let Some((file, pos)) = start else {
        return Body::default();
    };
    let words = &files[file];
    call_body(words, pos, scalar, |i| {
        names.get(format!("rv_{}", words[i]).as_str()).copied()
    })
}

#[cfg(not(rv_scanner))]
fn call_body(
    words: &Arc<Vec<String>>,
    first: usize,
    scalar: bool,
    lookup: impl Fn(usize) -> Option<u64>,
) -> Body {
    let words = &words[first..];
    if !words.first().is_some_and(|word| word == "{") {
        return Body::default();
    }
    let mut depth = 0;
    let mut callees = vec![];
    for (i, token) in words.iter().take(128).enumerate() {
        match token.as_str() {
            "{" => depth += 1,
            "}" if depth == 1 => {
                return Body {
                    size: i as u64 + 1,
                    callees,
                    scalar,
                }
            }
            "}" => depth -= 1,
            "spawn" | "@{" | "for" | "fn" => break,
            "(" => {
                if i > 1 && matches!(words[i - 2].as_str(), "." | "::") {
                    break;
                }
                let before = words[i - 1].as_str();
                if matches!(
                    before,
                    "(" | "["
                        | "{"
                        | ","
                        | "="
                        | ";"
                        | "!"
                        | "~"
                        | "&&"
                        | "||"
                        | "^"
                        | "&"
                        | "|"
                        | "+"
                        | "-"
                        | "*"
                        | "/"
                        | "%"
                        | "=="
                        | "!="
                        | "<="
                        | ">="
                        | "<<"
                        | "+="
                        | "-="
                        | "*="
                        | "/="
                        | "%="
                        | "return"
                        | "if"
                        | "while"
                        | "match"
                        | "break"
                        | "some"
                        | "none"
                        | "ok"
                        | "err"
                ) {
                    continue;
                }
                let Some(callee) = lookup(first + i - 1) else {
                    break;
                };
                callees.push(callee);
            }
            _ => (),
        }
    }
    Body::default()
}

// The caller keeps the single copy of the instrumented function body.
pub(super) fn scalar_wrapper(
    signature: &str, entry: &str, result: &str, target: &str, types: &str, names: &[String],
) -> String {
    #[cfg(rv_scanner)]
    {
        super::scanner::rv_scalar_wrapper(
            signature.into(), entry.into(), result.into(), target.into(), types.into(),
            super::scanner::RvList::new(names.to_vec()),
        )
    }
    #[cfg(not(rv_scanner))]
    {
        let args = names.iter().map(|name| format!("p_{name}")).collect::<Vec<_>>().join(",");
        let forward = entry.replace("mut p_", "p_");
        format!("{signature} {forward} -> {result} {{ __scalar_{target}{types}({args}) }}\n")
    }
}
