// SPDX-License-Identifier: GPL-3.0-only
//! Lazy binary search in a sorted, tab-separated string. A lookup visits
//! only the lines on its search path. The editor can still read every row
//! in order without populating the compiler's lookup cache.
#[cfg(rv_scanner)]
use super::scanner;
use std::cmp::Ordering;
use std::sync::OnceLock;

type Columns = (&'static str, &'static str, &'static str);

pub(super) struct Index<T> {
    source: &'static str,
    root: OnceLock<Option<Box<Entry<T>>>>,
}

struct Entry<T> {
    columns: Columns,
    value: OnceLock<T>,
    before: Index<T>,
    after: Index<T>,
}

#[cfg(rv_scanner)]
fn columns(line: &'static str) -> Columns {
    let (first, second) = scanner::rv_catalog_columns(line.len() as u64, |i| {
        line.as_bytes()[i as usize].into()
    }).expect("invalid API row");
    let (first, second) = (first as usize, second as usize);
    (&line[..first], &line[first+1..second], line.get(second+1..).unwrap_or(""))
}

#[cfg(not(rv_scanner))]
fn columns(line: &'static str) -> Columns {
    let (module, rest) = line.split_once('\t').expect("invalid API row");
    let (name, values) = rest.split_once('\t').unwrap_or((rest, ""));
    (module, name, values)
}

impl<T> Index<T> {
    pub(super) const fn new(source: &'static str) -> Self {
        Self {
            source,
            root: OnceLock::new(),
        }
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = Columns> {
        self.source
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(columns)
    }

    #[cfg(rv_scanner)]
    fn split(&self) -> Option<Box<Entry<T>>> {
        let bytes = self.source.as_bytes();
        let row = scanner::rv_catalog_pivot(bytes.len() as u64, |i| bytes[i as usize].into())?;
        Some(Box::new(Entry {
            columns: columns(&self.source[row.p_start as usize..row.p_end as usize]),
            value: OnceLock::new(),
            before: Self::new(&self.source[..row.p_before as usize]),
            after: Self::new(&self.source[row.p_after as usize..row.p_limit as usize]),
        }))
    }

    #[cfg(not(rv_scanner))]
    fn split(&self) -> Option<Box<Entry<T>>> {
        let mut source = self.source;
        while !source.is_empty() {
            // The middle byte can be inside a multibyte character. Slice
            // only at newlines, even for a Windows checkout.
            let middle = source.len() / 2;
            let start = source.as_bytes()[..middle]
                .iter()
                .rposition(|&b| b == b'\n')
                .map_or(0, |i| i + 1);
            let (before, mut rest) = source.split_at(start);
            while !rest.is_empty() {
                let (line, after) = rest.split_once('\n').unwrap_or((rest, ""));
                let line = line.strip_suffix('\r').unwrap_or(line);
                if !line.is_empty() && !line.starts_with('#') {
                    return Some(Box::new(Entry {
                        columns: columns(line),
                        value: OnceLock::new(),
                        before: Self::new(before),
                        after: Self::new(after),
                    }));
                }
                rest = after;
            }
            // The right half was entirely comments or blank lines.
            source = before;
        }
        None
    }

    pub(super) fn find(
        &self,
        module: &str,
        name: &str,
        parse: impl FnOnce(Columns) -> T,
    ) -> Option<&T> {
        let entry = self.search(module, Some(name))?;
        Some(entry.value.get_or_init(|| parse(entry.columns)))
    }

    pub(super) fn contains_module(&self, module: &str) -> bool {
        self.search(module, None).is_some()
    }

    #[cfg(rv_scanner)]
    fn search(&self, module: &str, name: Option<&str>) -> Option<&Entry<T>> {
        use scanner::rv_CatalogSide as Side;
        let mut current: Option<&Entry<T>> = None;
        let found = scanner::rv_catalog_search(|side| {
            let section = match side {
                Side::v_Root => self,
                Side::v_Before => &current?.before,
                Side::v_After => &current?.after,
            };
            let entry = section.root.get_or_init(|| section.split()).as_deref()?;
            current = Some(entry);
            let (owner, item, _) = entry.columns;
            let order = module.cmp(owner).then_with(|| name.map_or(Ordering::Equal, |s| s.cmp(item)));
            Some(order as i64)
        });
        if found { current } else { None }
    }

    #[cfg(not(rv_scanner))]
    fn search(&self, module: &str, name: Option<&str>) -> Option<&Entry<T>> {
        let mut section = self;
        loop {
            let entry = section.root.get_or_init(|| section.split()).as_ref()?;
            let (owner, item, _) = entry.columns;
            match module.cmp(owner).then_with(|| name.map_or(Ordering::Equal, |s| s.cmp(item))) {
                Ordering::Less => section = &entry.before,
                Ordering::Greater => section = &entry.after,
                Ordering::Equal => return Some(entry),
            }
        }
    }
}
