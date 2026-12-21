// SPDX-License-Identifier: GPL-3.0-only
//! Strip field modifiers once before signature discovery. Keep the same
//! record layout and token offsets for all existing parser passes.
use super::{
    constants::{Failure, Source},
    generics, modules, signatures, symbols,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default)]
pub(super) struct Record {
    module: String,
    private: BTreeSet<String>,
}

#[derive(Default)]
pub(super) struct Records {
    pub namespace: String,
    declarations: BTreeMap<String, Record>,
}

impl Records {
    pub fn collect(
        &mut self,
        index: usize,
        module: &str,
        source: &mut Source,
    ) -> Result<(), Failure> {
        if !source.words.iter().any(|s| s == "private") {
            return Ok(());
        }
        let symbols = symbols::source_symbols(&mut source.words);
        let words = &source.words;
        let mut skip = BTreeSet::new();
        for item in symbols {
            let first = item.first;
            if words[first] != "struct" || item.end <= first + 3 || words[item.end - 1] != ")" {
                continue;
            }
            let open = generics::after(words, first + 2);
            if open >= item.end || words[open] != "(" {
                continue;
            }
            let label = &words[first + 1];
            let mut rule = Record {
                module: module.into(),
                ..Default::default()
            };
            for arg in signatures::parameters(words, open, item.end - 1) {
                let pos = arg.start;
                if words[pos] != "private"
                    || pos + 1 >= arg.name
                    || matches!(words[pos + 1].as_str(), "<" | "." | ":")
                {
                    continue;
                }
                if first != 0 && matches!(words[first - 1].as_str(), "json" | "sparse" | "csv") {
                    return Err((index, pos, format!("automatic decoding would bypass private fields of {label}. Decode a public record and validate it first")));
                }
                rule.private.insert(words[arg.name].clone());
                skip.insert(pos);
            }
            if !rule.private.is_empty() {
                self.declarations
                    .insert(modules::symbol(module, label), rule);
            }
        }
        if !skip.is_empty() {
            let Source { words, starts } = std::mem::take(source);
            for (i, (word, start)) in words.into_iter().zip(starts).enumerate() {
                if !skip.contains(&i) {
                    source.words.push(word);
                    source.starts.push(start);
                }
            }
        }
        Ok(())
    }

    fn external(&self, name: &str) -> Option<&Record> {
        self.declarations
            .get(name)
            .filter(|r| r.module != self.namespace)
    }

    pub fn hidden(&self, name: &str, field: &str) -> bool {
        self.external(name)
            .is_some_and(|r| r.private.contains(field))
    }

    pub fn restricted(&self, target: &str) -> bool {
        target
            .strip_prefix("rv_")
            .and_then(|name| self.external(name))
            .is_some_and(|r| !r.private.is_empty())
    }
}
