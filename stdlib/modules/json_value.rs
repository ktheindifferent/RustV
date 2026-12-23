// SPDX-License-Identifier: GPL-3.0-only
// Shared by the SDK and the playground TOML adapter.
pub type Value = serde_json::Value;
pub async fn rv_value<T: serde::Serialize>(value: T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| error.to_string())
}

pub async fn rv_encode(value: Value) -> String {
    value.to_string()
}

pub async fn rv_is_null(value: Value) -> bool {
    value.is_null()
}
