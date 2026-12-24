// SPDX-License-Identifier: GPL-3.0-only
//! Lend all token vectors to RustV together so forward references can
//! cross file boundaries. Convert only the final constants to host values.
use super::super::scanner::{
    rv_Constant as Constant, rv_ConstantResult, rv_fold_constants, rv_scalar_constant, RvList,
    RvMap,
};
use super::{BTreeMap, Checked, Edits, Result, Source, Value, Values, Width};

fn decode(value: Constant) -> Value {
    match value {
        Constant::v_Integer(name, bits) => {
            let width = Width::named(&name).expect("checked integer type");
            Value::Integer(width.wrap(i128::from(bits)), width)
        }
        Constant::v_Single(x) => Value::Float(x),
        Constant::v_Double(x) => Value::Double(x),
        Constant::v_Flag(b) => Value::Bool(b),
        Constant::v_Quoted(s) => Value::Text(s.into()),
    }
}

fn encode(value: &Value) -> Constant {
    match value {
        Value::Integer(n, width) => {
            let mask = u64::MAX >> (64 - width.bits);
            Constant::v_Integer(width.name.to_owned(), *n as u64 & mask)
        }
        Value::Float(x) => Constant::v_Single(*x),
        Value::Double(x) => Constant::v_Double(*x),
        Value::Bool(b) => Constant::v_Flag(*b),
        Value::Text(s) => Constant::v_Quoted(s.to_string()),
    }
}

pub(super) fn resolve(sources: &mut [Source]) -> Checked<(Values, Edits)> {
    let files = RvList::from_vec(
        sources
            .iter_mut()
            .map(|src| RvList::from_vec(std::mem::take(&mut src.words)))
            .collect(),
    );
    let result = rv_fold_constants(files.clone());
    for (source, tokens) in sources.iter_mut().zip(files.into_vec()) {
        source.words = tokens.into_vec();
    }
    let entries = match result {
        rv_ConstantResult::v_Values(entries) => entries.into_vec(),
        rv_ConstantResult::v_Failed(file, at, issue) => {
            return Err((file as usize, at as usize, issue))
        }
    };
    let mut values = Values::new();
    if entries.is_empty() {
        return Ok((values, Vec::new()));
    }
    let mut edits = vec![BTreeMap::new(); sources.len()];
    for item in entries {
        let def = item.p_source;
        let value = decode(item.p_value);
        edits[def.p_file as usize].insert(
            def.p_start as usize,
            (def.p_expr as usize, def.p_end as usize, value.literal()),
        );
        values.insert(item.p_name, value);
    }
    Ok((values, edits))
}

pub(in super::super) fn scalar(words: &[String], values: &Values) -> Result<Value> {
    let known = words
        .iter()
        .filter_map(|name| values.get(name).map(|value| (name.clone(), encode(value))))
        .collect::<BTreeMap<_, _>>();
    rv_scalar_constant(RvList::from_vec(words.to_vec()), RvMap::from(known)).map(decode)
}
