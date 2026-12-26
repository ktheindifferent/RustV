// SPDX-License-Identifier: GPL-3.0-only
//! Pure SDK data operations. Only explicitly supplied input is visible.
use super::*;
use crate::{csv_format as csv, docopt, stats};

fn summary(value: stats::Summary) -> Reply {
    reply((
        value.p_count.to_string(),
        value.p_minimum.to_string(),
        value.p_maximum.to_string(),
        value.p_mean.to_string(),
        value.p_variance.to_string(),
        value.p_stddev.to_string()
    ))
}

fn reals(value: &Value) -> Result<RvList<f64>, String> {
    Ok(RvList::new(
        value
            .as_array()
            .ok_or("expected a list")?
            .iter()
            .map(real)
            .collect::<Result<_, _>>()?,
    ))
}

// Keep the existing VM field names on the wire. The RustV dialect
// itself has no dependency on Serde.
macro_rules! csv_dialect {
    ($($field:ident),+) => {
        fn dialect(value: &Value) -> Result<csv::Dialect, String> {
            Ok(csv::Dialect {
                $($field: ready(crate::json::rv_from_value(
                    value.get(stringify!($field)).cloned().unwrap_or_default()
                ))?,)+
            })
        }

        fn wire_dialect(spec: csv::Dialect) -> Reply {
            Ok(fields([ $((stringify!($field), reply(spec.$field)?)),+ ]))
        }
    }
}

csv_dialect!(
    p_delimiter, p_headers, p_flexible, p_quote, p_quoting, p_double_quote, p_escape,
    p_quote_style, p_record_end, p_crlf
);

pub(super) async fn dispatch(op: &str, v: &Value) -> Reply {
    let (a, b, c, d) = (&v[1], &v[2], &v[3], &v[4]);
    match op {
        "docopt.parse" => {
            let version = if d.is_null() { None } else { Some(text(d)?) };
            match docopt::rv_parse(text(a)?, RvList::new(strings(b)?), flag(c)?, version).await {
                Ok(matches) => save(Object::Options(matches)),
                Err(e) => Ok(fields([
                    ("stderr", reply(e.p_stderr)?),
                    ("message", Value::from(e.p_message)),
                    ("status", reply(e.p_status)?),
                ])),
            }
        }
        "docopt.flag" => reply(docopt::rv_flag(handle!(a, Options), text(b)?).await),
        "docopt.count" => reply(docopt::rv_count(handle!(a, Options), text(b)?).await),
        "docopt.value" => reply(docopt::rv_value(handle!(a, Options), text(b)?).await),
        "docopt.values" => reply(docopt::rv_values(handle!(a, Options), text(b)?)
            .await
            .elements()
            .collect::<Vec<_>>()),
        "docopt.number" => reply(docopt::rv_number(handle!(a, Options), text(b)?)
            .await?
            .map(|x| x.to_string())),
        "stats.series" => save(Object::Series(stats::rv_series().await)),
        "stats.add" => save(Object::Series(
            stats::rv_add(handle!(a, Series), real(b)?).await?,
        )),
        "stats.combine" => save(Object::Series(
            stats::rv_combine(handle!(a, Series), handle!(b, Series)).await?,
        )),
        "stats.summary" => stats::rv_summary(handle!(a, Series))
            .await
            .map_or_else(|| Ok(Value::default()), summary),
        "stats.summarize" => summary(stats::rv_summarize(reals(a)?).await?),
        "stats.median" => reply(stats::rv_median(reals(a)?).await?.to_string()),
        "csv.row" => reply(csv::rv_row(RvList::new(strings(a)?)).await),
        "csv.dialect" => wire_dialect(csv::rv_dialect().await),
        "csv.parse" => {
            let rows = csv::codec::rv__parse(text(a)?, 16384)?;
            reply(rows.into_vec().into_iter().map(|row| row.into_vec()).collect::<Vec<_>>())
        }
        "csv.decode_rows" => {
            let rows = csv::codec::rv__decode_rows(bytes(a)?, dialect(b)?, 16384)?;
            Ok(array(
                rows.elements()
                    .map(|row| {
                        array(
                            row.elements()
                                .map(|v| Value::from(wire_hex(v)))
                                .collect(),
                        )
                    })
                    .collect(),
            ))
        }
        "csv.encode_rows" => {
            let rows = a
                .as_array()
                .ok_or("expected a list")?
                .iter()
                .map(|row| {
                    row.as_array()
                        .ok_or("expected a CSV row")?
                        .iter()
                        .map(bytes)
                        .collect::<Result<Vec<_>, String>>()
                        .map(RvList::new)
                })
                .collect::<Result<Vec<_>, String>>()?;
            reply(wire_hex(
                csv::rv_encode_rows(RvList::new(rows), dialect(b)?).await?
            ))
        }
        "csv.align_tabs" => {
            let input = bytes(a)?;
            let (width, padding) = (number(b)?, number(c)?);
            if width > 1024
                || padding > 1024
                || input.iter().filter(|&&c| c == b'\t').count() > 16384
            {
                return Err("table exceeds the playground limit".into());
            }
            let output = csv::codec::rv__align_tabs(
                input,
                width,
                padding,
                MAX_TEXT as u64,
                "table exceeds the playground limit".into(),
            )?;
            reply(wire_hex(output))
        }
        "regex.compile_bytes" => save(Object::BytePattern(regex::rv__binary(
            text(a)?,
            flag(b)?,
            flag(c)?,
            flag(d)?,
            2 << 20,
        )?)),
        "regex.matches_bytes" => reply(regex::rv_matches_bytes(handle!(a, BytePattern), bytes(b)?)),
        "regex.replace_bytes" => {
            let program = handle!(a, BytePattern).p_engine;
            let plan = regex::rv__template(program.clone(), bytes(c)?, flag(&v[5])?);
            let output = regex::rv__rewrite(program, bytes(b)?, plan, number(d)?, MAX_TEXT as u64)
                .ok_or("regex output exceeds the playground limit")?;
            reply(wire_hex(output))
        }
        _ => Err("unknown SDK data operation".into()),
    }
}
