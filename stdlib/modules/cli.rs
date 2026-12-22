// SPDX-License-Identifier: GPL-3.0-only
//! Typed, non-exiting command line parser. Keep native paths until a caller
//! explicitly requests text. Only report() performs output.
use clap::{
    builder::{PossibleValue, PossibleValuesParser, TypedValueParser},
    parser::ValueSource,
    Arg, ArgAction, ColorChoice,
};
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::{io::Write, path::PathBuf, sync::Arc};

#[allow(
    dead_code,
    unused_imports,
    unused_parens,
    unused_braces,
    non_camel_case_types,
    non_snake_case
)]
mod definitions {
    use crate as rustv_modules;
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/cli.rs"));
}
use definitions::rv__Kind as Kind;
pub use definitions::{
    rv_after_help, rv_alias, rv_allow_hyphen, rv_alphabetical, rv_author, rv_choice_alias,
    rv_choices, rv_command, rv_command_alias, rv_completion, rv_conflicts, rv_count,
    rv_default_value, rv_describe_choices, rv_display_name, rv_file, rv_fixed_width, rv_flag,
    rv_help_template, rv_help_width, rv_hidden, rv_hidden_command, rv_hide_choices,
    rv_hide_default, rv_ignore_case, rv_long_about, rv_manpage, rv_nonzero, rv_number, rv_operand,
    rv_overrides, rv_path_hint, rv_positional, rv_range, rv_repeat, rv_require_command,
    rv_required, rv_required_unless, rv_requires, rv_short_only, rv_subcommand, rv_summary,
    rv_value, rv_visible_alias,
};
pub type Argument = definitions::rv_Argument;
pub type Command = definitions::rv_Command;

impl Argument {
    fn build(self) -> Arg {
        let takes_value = !matches!(self.p_kind, Kind::v_Flag | Kind::v_Count);
        let mut arg = Arg::new(self.p_name.clone())
            .required(self.p_required)
            .hide(self.p_hidden);
        if !self.p_positional {
            if !self.p_short_only {
                arg = arg.long(self.p_name.clone());
            }
            arg = arg
                .aliases(self.p_aliases.into_vec())
                .visible_aliases(self.p_visible_aliases.into_vec());
            for alias in self.p_short_aliases.into_vec() {
                arg = arg.short_alias(alias.chars().next().expect("validated short alias"));
            }
            for alias in self.p_visible_shorts.into_vec() {
                arg = arg.visible_short_alias(alias.chars().next().expect("validated short alias"));
            }
            if let Some(short) = self.p_short.chars().next() {
                arg = arg.short(short);
            }
        }
        if !self.p_unless.as_slice().is_empty() {
            arg = arg.required_unless_present_any(self.p_unless.into_vec());
        }
        if self.p_path_hint {
            arg = arg.value_hint(clap::ValueHint::AnyPath);
        }
        if self.p_insensitive {
            arg = arg.ignore_case(true);
        }
        let bounds = self
            .p_range
            .map(|(low, high)| low.max(u64::from(self.p_nonzero))..=high);
        let insensitive = self.p_insensitive;
        let key = move |name: &str| {
            if insensitive {
                name.to_ascii_lowercase()
            } else {
                name.to_owned()
            }
        };
        let mut canonical = std::collections::HashMap::new();
        if !self.p_choice_aliases.as_slice().is_empty() {
            for choice in self.p_choices.as_slice() {
                canonical.insert(key(choice), choice.clone());
            }
            for (value, alias) in self.p_choice_aliases.as_slice() {
                canonical.insert(key(alias), value.clone());
            }
        }
        let action = match self.p_kind {
            Kind::v_Flag => ArgAction::SetTrue,
            Kind::v_Count => ArgAction::Count,
            _ if self.p_repeat => ArgAction::Append,
            _ => ArgAction::Set,
        };
        arg = arg
            .action(action)
            .hide_default_value(self.p_hide_default)
            .hide_possible_values(self.p_hide_choices);
        if self.p_repeat && self.p_positional {
            arg = arg.num_args(1..);
        }
        if takes_value {
            arg = arg.allow_hyphen_values(self.p_hyphen);
            if !self.p_label.is_empty() {
                arg = arg.value_name(self.p_label);
            }
        }
        if let Some(value) = self.p_default {
            arg = arg.default_value(value);
        }
        arg =
            match self.p_kind {
                Kind::v_Number => {
                    if let Some(range) = bounds {
                        arg.value_parser(clap::value_parser!(u64).range(range))
                    } else if self.p_nonzero {
                        arg.value_parser(|raw: &str| {
                            raw.parse::<std::num::NonZeroU64>()
                                .map(std::num::NonZeroU64::get)
                        })
                    } else {
                        arg.value_parser(clap::value_parser!(u64))
                    }
                }
                Kind::v_Path => arg.value_parser(clap::value_parser!(PathBuf)),
                Kind::v_Text if !self.p_choices.as_slice().is_empty() => {
                    let values = self
                        .p_choices
                        .into_vec()
                        .into_iter()
                        .enumerate()
                        .map(|(idx, choice)| {
                            let mut item = PossibleValue::new(choice.clone());
                            for (value, alias) in self.p_choice_aliases.as_slice() {
                                if *value == choice {
                                    item = item.alias(alias.clone());
                                }
                            }
                            match self.p_descriptions.as_slice().get(idx) {
                                Some(description) if !description.is_empty() => {
                                    item.help(description.clone())
                                }
                                _ => item,
                            }
                        })
                        .collect::<Vec<_>>();
                    let parser = PossibleValuesParser::new(values);
                    if canonical.is_empty() {
                        arg.value_parser(parser)
                    } else {
                        arg.value_parser(parser.map(move |value| {
                            canonical.get(&key(&value)).cloned().unwrap_or(value)
                        }))
                    }
                }
                _ => arg,
            };
        let summary = self
            .p_summary
            .as_deref()
            .unwrap_or_else(|| self.p_help.split("\n\n").next().unwrap_or_default());
        arg = arg.help(summary.to_owned());
        if summary != self.p_help {
            arg = arg.long_help(self.p_help);
        }
        for name in self.p_requires.into_vec() {
            arg = arg.requires(name);
        }
        arg.conflicts_with_all(self.p_conflicts.into_vec())
            .overrides_with_all(self.p_overrides.into_vec())
    }
}

impl Command {
    fn build(self) -> clap::Command {
        let mut cmd = clap::Command::new(self.p_name)
            .color(ColorChoice::Never)
            .hide(self.p_hidden)
            .max_term_width(self.p_width as usize);
        if self.p_alphabetical {
            cmd = cmd.next_display_order(None);
        }
        if let Some(text) = self.p_long_about {
            cmd = cmd.long_about(text);
        }
        cmd = cmd.aliases(self.p_aliases.into_vec());
        if let Some(name) = self.p_author {
            cmd = cmd.author(name);
        }
        if let Some(width) = self.p_fixed_width {
            cmd = cmd.term_width(width as usize);
        }
        if !self.p_version.is_empty() {
            cmd = cmd.version(self.p_version);
        }
        if !self.p_about.is_empty() {
            cmd = cmd.about(self.p_about);
        }
        if let Some(template) = self.p_template {
            cmd = cmd.help_template(template);
        }
        if let Some(text) = self.p_after_help {
            cmd = cmd.after_help(text);
        }
        if let Some(name) = self.p_display_name {
            cmd = cmd.display_name(name);
        }
        if self.p_needs_command {
            cmd = cmd.subcommand_required(true).arg_required_else_help(true);
        }
        for arg in self.p_args.into_vec() {
            cmd = cmd.arg(arg.build());
        }
        for child in self.p_children.into_vec() {
            cmd = cmd.subcommand(child.build());
        }
        cmd
    }
}

pub type Matches = Arc<clap::ArgMatches>;

#[derive(Clone)]
pub struct Diagnostic {
    pub p_message: String,
    pub p_status: u64,
    pub p_stderr: bool,
}

async fn parse(
    spec: Command,
    argv: impl IntoIterator<Item = PathBuf>,
) -> Result<Matches, Diagnostic> {
    let name = spec.p_name.clone();
    definitions::rv__validate(spec.clone())
        .await
        .map_err(|e| Diagnostic {
            p_status: 2,
            p_stderr: true,
            p_message: format!("error: invalid command specification: {e}\n"),
        })?;
    spec.build()
        .try_get_matches_from(std::iter::once(PathBuf::from(name)).chain(argv))
        .map(Arc::new)
        .map_err(|err| Diagnostic {
            p_status: err.exit_code() as u64,
            p_stderr: err.use_stderr(),
            p_message: err.to_string(),
        })
}

pub async fn rv_parse(spec: Command, args: RvList<PathBuf>) -> Result<Matches, Diagnostic> {
    parse(spec, args.elements()).await
}

#[cfg(windows)]
#[path = "windows_arguments.rs"]
mod windows_arguments;

pub async fn rv_parse_args(spec: Command) -> Result<Matches, Diagnostic> {
    // Windows wildcard expansion can traverse directories. Keep it off
    // the executor, and leave shell expansion to the shell on Unix.
    #[cfg(windows)]
    let args = worker(windows_arguments::read).await.into_iter();
    #[cfg(not(windows))]
    let args = std::env::args_os()
        .map(PathBuf::from)
        .collect::<Vec<_>>()
        .into_iter();
    parse(spec, args.skip(1)).await
}

pub fn rv_report(diagnostic: Diagnostic) -> TaskFuture<u64> {
    Box::pin(worker(move || {
        fn write(mut out: impl Write, data: &[u8]) -> std::io::Result<()> {
            out.write_all(data)?;
            out.flush()
        }
        let bytes = diagnostic.p_message.as_bytes();
        let result = if diagnostic.p_stderr {
            write(std::io::stderr().lock(), bytes)
        } else {
            write(std::io::stdout().lock(), bytes)
        };
        if result.is_ok() {
            diagnostic.p_status
        } else {
            1
        }
    }))
}

pub async fn rv_has(matches: Matches, name: String) -> bool {
    matches.try_contains_id(&name).unwrap_or(false)
        && matches.value_source(&name) == Some(ValueSource::CommandLine)
}

pub async fn rv_get(matches: Matches, name: String) -> Option<String> {
    matches.try_get_one::<String>(&name).ok().flatten().cloned()
}

pub async fn rv_get_int(matches: Matches, name: String) -> Option<u64> {
    matches.try_get_one::<u64>(&name).ok().flatten().copied()
}

pub async fn rv_get_path(matches: Matches, name: String) -> Option<PathBuf> {
    matches
        .try_get_one::<PathBuf>(&name)
        .ok()
        .flatten()
        .cloned()
}

pub async fn rv_occurrences(matches: Matches, name: String) -> u64 {
    matches
        .try_get_one::<u8>(&name)
        .ok()
        .flatten()
        .copied()
        .unwrap_or(0)
        .into()
}

fn many<T: Clone + Send + Sync + 'static>(matches: &Matches, name: &str) -> RvList<T> {
    let values = matches
        .try_get_many::<T>(name)
        .ok()
        .flatten()
        .into_iter()
        .flatten()
        .cloned();
    RvList::new(values.collect())
}

pub async fn rv_values(matches: Matches, name: String) -> RvList<String> {
    many(&matches, &name)
}

pub async fn rv_numbers(matches: Matches, name: String) -> RvList<u64> {
    many(&matches, &name)
}

pub async fn rv_paths(matches: Matches, name: String) -> RvList<PathBuf> {
    many(&matches, &name)
}

pub async fn rv_selected(matches: Matches) -> Option<String> {
    matches.subcommand_name().map(str::to_owned)
}

pub async fn rv_child(matches: Matches, name: String) -> Option<Matches> {
    matches
        .subcommand()
        .filter(|(id, _)| *id == name)
        .map(|(_, child)| Arc::new(child.clone()))
}
