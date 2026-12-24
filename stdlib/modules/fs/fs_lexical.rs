// SPDX-License-Identifier: GPL-3.0-only
//! Supply native units and preserve their spelling when returning a path.
//! No conversion through lossy UTF-8, even for a single file name.
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::os::windows::ffi::{OsStrExt, OsStringExt};
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;

include!(concat!(env!("RUSTV_CORE_DIR"), "/fs_lexical.rs"));

pub(super) struct Native<'a> {
    path: &'a Path,
    #[cfg(windows)]
    units: Vec<u16>,
}

impl<'a> Native<'a> {
    pub(super) fn new(path: &'a Path) -> Self {
        Self {
            path,
            #[cfg(windows)]
            units: path.as_os_str().encode_wide().collect(),
        }
    }

    pub(super) fn len(&self) -> u64 {
        #[cfg(windows)]
        let size = self.units.len();
        #[cfg(not(windows))]
        let size = self.path.as_os_str().len();
        size as u64
    }

    fn at(&self, i: u64) -> u64 {
        #[cfg(windows)]
        let units = &self.units;
        #[cfg(not(windows))]
        let units = self.path.as_os_str().as_encoded_bytes();
        units[i as usize].into()
    }

    fn layout(&self) -> rustv::rv__Layout {
        #[cfg(windows)]
        let (prefix, literal) = match self.path.components().next() {
            Some(std::path::Component::Prefix(p)) => {
                (p.as_os_str().encode_wide().count() as u64, p.kind().is_verbatim())
            }
            _ => (0, false),
        };
        #[cfg(not(windows))]
        let (prefix, literal) = (0, false);
        rustv::rv__layout(self.len(), prefix, cfg!(windows), literal, self.path.has_root(), |i| self.at(i))
    }

    pub(super) fn parent_at(&self, end: u64) -> Option<u64> {
        let mut layout = self.layout();
        layout.p_size = end;
        rustv::rv_parent(layout, |i| self.at(i))
    }

    pub(super) fn part(&self, (start, end): (u64, u64)) -> Option<PathBuf> {
        let span = start as usize..end as usize;
        #[cfg(windows)]
        let name = std::ffi::OsString::from_wide(&self.units[span]);
        #[cfg(unix)]
        let name = std::ffi::OsStr::from_bytes(&self.path.as_os_str().as_bytes()[span]);
        #[cfg(not(any(unix, windows)))]
        let name = self.path.to_str()?.get(span)?;
        Some(PathBuf::from(name))
    }
}

pub async fn rv_parent(path: PathBuf) -> Option<PathBuf> {
    let value = Native::new(&path);
    let end = value.parent_at(value.len())?;
    value.part((0, end))
}

pub async fn rv_file_name(path: PathBuf) -> Option<PathBuf> {
    let value = Native::new(&path);
    value.part(rustv::rv_file_name(value.layout(), |i| value.at(i))?)
}

pub async fn rv_file_stem(path: PathBuf) -> Option<PathBuf> {
    let value = Native::new(&path);
    value.part(rustv::rv_file_stem(value.layout(), |i| value.at(i))?)
}

pub async fn rv_extension(path: PathBuf) -> Option<PathBuf> {
    let value = Native::new(&path);
    value.part(rustv::rv_extension(value.layout(), |i| value.at(i))?)
}

#[cfg(windows)]
fn prefix(path: &Path) -> Option<std::path::Prefix<'_>> {
    match path.components().next() {
        Some(std::path::Component::Prefix(p)) => Some(p.kind()),
        _ => None,
    }
}

pub async fn rv_relative_to(path: PathBuf, base: PathBuf) -> Option<PathBuf> {
    let name = Native::new(&path);
    let root = Native::new(&base);
    #[cfg(windows)]
    let same_prefix = prefix(&path) == prefix(&base);
    #[cfg(not(windows))]
    let same_prefix = true;
    let bounds = rustv::rv_relative_to(
        name.layout(), root.layout(), same_prefix, |i| name.at(i), |i| root.at(i),
    )?;
    name.part(bounds)
}

pub async fn rv_empty(path: PathBuf) -> bool {
    rustv::rv_empty(path.as_os_str().len() as u64)
}

pub async fn rv_os_equal(left: PathBuf, right: PathBuf) -> bool {
    let a = left.as_os_str().as_encoded_bytes();
    let b = right.as_os_str().as_encoded_bytes();
    rustv::rv_os_equal(
        a.len() as u64,
        b.len() as u64,
        |i| a[i as usize].into(),
        |i| b[i as usize].into(),
    )
}

fn combine(base: PathBuf, child: PathBuf, replace: bool) -> PathBuf {
    use rustv::rv__Merge as Merge;
    let a = Native::new(&base);
    let b = Native::new(&child);
    #[cfg(windows)]
    let drive = matches!(prefix(&base), Some(std::path::Prefix::Disk(_)));
    #[cfg(not(windows))]
    let drive = false;
    let edit = if replace {
        rustv::rv_with_file_name(a.layout(), b.layout(), drive, |i| a.at(i), |i| b.at(i))
    } else {
        rustv::rv_join_path(a.layout(), b.layout(), drive, |i| a.at(i), |i| b.at(i))
    };
    match edit {
        Merge::v_Keep => base,
        Merge::v_Replace => child,
        Merge::v_Append(end, slash) => {
            let mut value = if end == a.len() {
                base.into_os_string()
            } else {
                a.part((0, end)).expect("native prefix").into_os_string()
            };
            if slash {
                value.push(std::path::MAIN_SEPARATOR_STR);
            }
            value.push(child);
            value.into()
        }
        Merge::v_Verbatim(end, root, parts) => {
            let mut value = a.part((0, end)).expect("verbatim prefix").into_os_string();
            if root && parts.as_slice().is_empty() {
                value.push("\\");
            }
            for part in parts.as_slice() {
                let source = if part.p_child { &b } else { &a };
                let name = source.part((part.p_start, part.p_end)).expect("native component");
                value.push("\\");
                value.push(name);
            }
            value.into()
        }
    }
}

pub async fn rv_join_path(base: PathBuf, child: PathBuf) -> PathBuf {
    combine(base, child, false)
}

pub async fn rv_join(base: PathBuf, child: String) -> PathBuf {
    rustv::rv_join(base, child, |a, b| combine(a, b, false))
}

pub async fn rv_with_file_name(path: PathBuf, name: PathBuf) -> PathBuf {
    combine(path, name, true)
}

pub async fn rv_append_os(value: PathBuf, suffix: PathBuf) -> PathBuf {
    use rustv::rv__Merge as Merge;
    match rustv::rv_append_os(value.as_os_str().len() as u64, suffix.as_os_str().len() as u64) {
        Merge::v_Keep => value,
        Merge::v_Replace => suffix,
        Merge::v_Append(_, _) => {
            let mut joined = value.into_os_string();
            joined.push(suffix);
            joined.into()
        }
        Merge::v_Verbatim(..) => unreachable!("raw append has no components"),
    }
}

// Keep the native representation up to the final rendering step. ASCII
// bytes can be read directly. Share one allocation for multibyte reads.
#[cfg(not(windows))]
fn decode(path: &Path) -> (u64, impl Fn(u64) -> (Option<u64>, u64) + '_) {
    use crate::native_core::rustv::rustv_modules::bytes::rv__utf8_point;
    let raw = path.as_os_str().as_encoded_bytes();
    let end = raw.len() as u64;
    let shared = std::cell::OnceCell::<std::sync::Arc<[u8]>>::new();
    (end, move |i| {
        let first = raw[i as usize];
        if first.is_ascii() {
            (Some(first.into()), i + 1)
        } else {
            rv__utf8_point(shared.get_or_init(|| raw.into()).clone(), i, end)
        }
    })
}

#[cfg(windows)]
fn decode(path: &Path) -> (u64, impl Fn(u64) -> (Option<u64>, u64) + '_) {
    let native = Native::new(path);
    let end = native.len();
    (end, move |i| rustv::rv__wide_point(i, end, |index| native.at(index)))
}

pub async fn rv_display(path: PathBuf) -> String {
    let (end, point) = decode(&path);
    rustv::rv_display(end, point)
}

pub async fn rv_to_text(path: PathBuf) -> Option<String> {
    let (end, point) = decode(&path);
    rustv::rv_to_text(end, point)
}
