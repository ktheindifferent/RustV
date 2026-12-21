// SPDX-License-Identifier: GPL-3.0-only
//! Search projects selected by the client. Never walk an entire directory tree.
use super::{
    index::{Document, Key},
    protocol::{normalize, path, quote},
    workspace, Buffers, Result, Value,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

pub(super) fn roots(params: &Value) -> BTreeSet<PathBuf> {
    let mut roots = BTreeSet::new();
    if let Ok(folders) = params.field("workspaceFolders").and_then(Value::list) {
        for folder in folders {
            if let Ok(file) = folder.field("uri").and_then(Value::text).and_then(path) {
                roots.insert(file);
            }
        }
    }
    if roots.is_empty() {
        if let Ok(file) = params.field("rootUri").and_then(Value::text).and_then(path) {
            roots.insert(file);
        }
    }
    roots
}

pub(super) fn symbols(params: &Value, roots: &BTreeSet<PathBuf>, open: &Buffers) -> Result<String> {
    let query = params
        .field("query")?
        .text()?
        .trim()
        .to_ascii_lowercase()
        .replace("::", ".");
    let mut files = open.keys().cloned().collect::<BTreeSet<_>>();
    let mut folders = roots.clone();
    for file in open.keys() {
        if let Some(dir) = file.parent().and_then(workspace::root) {
            folders.insert(dir.to_owned());
        }
    }
    let mut groups = vec![];
    for folder in folders {
        if let Ok(project) = workspace::Project::load(&folder) {
            files.extend(
                project
                    .tests()
                    .unwrap_or_default()
                    .into_iter()
                    .map(normalize),
            );
            let selected = project.files.into_iter().map(normalize).collect::<Vec<_>>();
            files.extend(selected.iter().cloned());
            groups.push((project.packages, selected));
        }
    }
    let docs = files
        .into_iter()
        .filter_map(|file| Document::read(&file, open).map(|doc| (file, doc)))
        .collect::<BTreeMap<_, _>>();
    let mut namespaces = BTreeMap::new();
    for (packages, selected) in groups {
        let scope = packages.modules(
            selected
                .iter()
                .filter_map(|file| Some((file.as_path(), docs.get(file)?.namespace.as_str()))),
        );
        for file in selected {
            if let Some(doc) = docs.get(&file) {
                let ns = scope.namespace(packages.owner(&file), &doc.namespace);
                if ns != doc.namespace {
                    namespaces.insert(file, ns);
                }
            }
        }
    }
    let mut hits = vec![];
    for (file, doc) in &docs {
        let ns = namespaces.get(file).unwrap_or(&doc.namespace);
        for def in &doc.definitions {
            let owner = match &def.key {
                Key::Binding(..) | Key::Api(..) => continue,
                Key::Module(..) => ns.rsplit_once('.').map_or("", |(key, _)| key).to_owned(),
                Key::Item(..) => ns.clone(),
                Key::Method(_, ty, _) | Key::Field(_, ty, _) | Key::Variant(_, ty, _) => {
                    qualified(ns, ty)
                }
            };
            let name = qualified(&owner, &def.name).to_ascii_lowercase();
            if !name.contains(&query) {
                continue;
            }
            let row = format!(
                r#"{{"name":{},"kind":{},"containerName":{},"location":{}}}"#,
                quote(&def.name),
                def.kind,
                quote(&owner),
                doc.location(def.index)
            );
            hits.push((
                !def.name.to_ascii_lowercase().starts_with(&query),
                name,
                row,
            ));
        }
    }
    hits.sort_unstable();
    Ok(format!(
        "[{}]",
        hits.into_iter()
            .map(|(_, _, row)| row)
            .collect::<Vec<_>>()
            .join(",")
    ))
}

fn qualified(owner: &str, name: &str) -> String {
    if owner.is_empty() {
        name.into()
    } else {
        format!("{owner}.{name}")
    }
}
