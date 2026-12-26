// SPDX-License-Identifier: GPL-3.0-only
// Shared by native, embedded and browser runtimes. Host traits live in map_serde.rs.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RvList<T>(Arc<Vec<T>>);

// A dedicated wrapper prevents implicit field access through
// Arc's Deref implementation. A copy shares only immutable storage.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RvBox<T>(Arc<T>);

// Both lists and ordered sets serialize as sequences.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RvSet<T: Ord>(Arc<std::collections::BTreeSet<T>>);

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct RvMap<K: Ord, V>(Arc<std::collections::BTreeMap<K, V>>);
