// SPDX-License-Identifier: GPL-3.0-only
//! Translate SDK values and SQLite callback arguments. The generated
//! module owns the common acceptance rules for both packages.
use rusqlite::{
    fallible_iterator::FallibleIterator,
    hooks::{AuthAction, AuthContext, Authorization},
    types::Value as SqlValue,
    Batch, Connection, Statement,
};
use rustv_modules::json::Value;
use std::sync::atomic::{AtomicBool, Ordering};

include!(concat!(env!("RUSTV_CORE_DIR"), "/sqlite_policy.rs"));

pub(super) use rustv::rv__SqlMode as Mode;
use rustv::{rv__SqlAction as Action, rv__SqlArgument as Argument, rv__SqlValue as Input};

pub(super) fn statement<'a>(
    db: &'a Connection,
    sql: &str,
    reading: bool,
) -> Result<Statement<'a>, String> {
    let mut batch = Batch::new(db, sql);
    let item = batch.next().map_err(|e| e.to_string())?.ok_or(if reading {
        "expected one query"
    } else {
        "empty SQL statement"
    })?;
    rustv::rv__sql_statement(reading, item.readonly(), item.column_count() as u64, || {
        batch
            .next()
            .map(|next| next.is_some())
            .map_err(|e| e.to_string())
    })?;
    Ok(item)
}

pub(super) fn parameter(value: Value, budget: Option<&mut u64>) -> Result<SqlValue, String> {
    let text = value.as_str();
    let input = if value.is_null() {
        Input::v_Null
    } else if let Some(flag) = value.as_bool() {
        Input::v_Flag(flag)
    } else if let Some(s) = text {
        Input::v_Utf8(s.len() as u64)
    } else if value.is_f64() {
        Input::v_Real(value.as_f64())
    } else if let Some(n) = value.as_i64() {
        Input::v_Integer(n)
    } else if value.as_u64().is_some() {
        Input::v_Wide
    } else {
        Input::v_Composite
    };
    let checked = rustv::rv__sql_parameter(
        input,
        budget.as_deref().copied().unwrap_or(0),
        budget.is_some(),
    )?;
    if let Some(left) = budget {
        *left = checked.p_remaining;
    }
    Ok(match checked.p_argument {
        Argument::v_Null => SqlValue::Null,
        Argument::v_Utf8 => SqlValue::Text(text.ok_or("expected text parameter")?.to_owned()),
        Argument::v_Integer(n) => SqlValue::Integer(n),
        Argument::v_Real(n) => SqlValue::Real(n),
    })
}

pub(super) fn authorize(
    ctx: AuthContext<'_>,
    mode: Mode,
    created: Option<&AtomicBool>,
) -> Authorization {
    let action = match ctx.action {
        AuthAction::Read { .. } | AuthAction::Select | AuthAction::Recursive => Action::v_Read,
        AuthAction::Function { function_name } => {
            Action::v_Function(function_name.eq_ignore_ascii_case("load_extension"))
        }
        AuthAction::Transaction { .. } => Action::v_Transaction,
        AuthAction::Pragma {
            pragma_name: "application_id" | "user_version",
            pragma_value: None,
        } => Action::v_Header,
        AuthAction::CreateTable { .. } | AuthAction::CreateIndex { .. } => Action::v_Create,
        AuthAction::Reindex { .. } => Action::v_Reindex,
        AuthAction::Insert { table_name } | AuthAction::Update { table_name, .. } => {
            Action::v_Edit(table_name == "sqlite_master")
        }
        AuthAction::Delete { .. } => Action::v_Delete,
        _ => Action::v_Other,
    };
    let creation = matches!(action, Action::v_Create);
    let indirect = ctx.accessor.is_some();
    let foreign = ctx.database_name.is_some_and(|name| name != "main");
    if !rustv::rv__sql_allows(mode, action, indirect, foreign) {
        return Authorization::Deny;
    }
    if let (true, Some(mark)) = (creation, created) {
        mark.store(true, Ordering::Relaxed);
    }
    Authorization::Allow
}
