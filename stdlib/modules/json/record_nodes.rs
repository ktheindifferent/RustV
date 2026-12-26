// SPDX-License-Identifier: GPL-3.0-only
// Both formats assemble the same scanner-owned nodes.
use crate::json_scan::rustv::{rv_Value as Tree, rv__Node as Node, RvList, RvMap};

pub(super) async fn rv_null_node() -> Tree {
    Tree(Node::v_Null)
}

pub(super) async fn rv_flag_node(value: bool) -> Tree {
    Tree(Node::v_Flag(value))
}

pub(super) async fn rv_unsigned_node(value: u64) -> Tree {
    Tree(Node::v_Unsigned(value))
}

pub(super) async fn rv_negative_node(value: i64) -> Tree {
    Tree(Node::v_Negative(value))
}

pub(super) async fn rv_real_node(value: f64) -> Tree {
    Tree(Node::v_Real(value))
}

pub(super) async fn rv_text_node(value: String) -> Tree {
    Tree(Node::v_String(value))
}

pub(super) async fn rv_array_node(items: super::RvList<Tree>) -> Tree {
    Tree(Node::v_Array(RvList::from_shared(items.into_shared())))
}

pub(super) async fn rv_object_node(fields: super::RvMap<String, Tree>) -> Tree {
    Tree(Node::v_Object(RvMap::from(fields.into_map())))
}
