// SPDX-License-Identifier: GPL-3.0-only
//! Typed, non-exiting command line parser. Keep native paths until a caller
//! explicitly requests text. Only report() performs output.
use clap::{
    builder::{PossibleValue, PossibleValuesParser, TypedValueParser},
    parser::ValueSource,
    Arg, ArgAction, ColorChoice,
};
use rustv_std::{prelude::TaskFuture, worker, RvList};
use std::{collections::HashSet, io::Write, path::PathBuf, sync::Arc};

#[allow(
    dead_code,
    unused_parens,
    unused_braces,
    non_camel_case_types,
    non_snake_case
)]
mod definitions {
    use rustv_std::prelude::*;
    include!(concat!(env!("RUSTV_CORE_DIR"), "/cli.rs"));
}
use definitions::rv__Kind as Kind;
pub use definitions::{
    rv_after_help, rv_alias, rv_allow_hyphen, rv_alphabetical, rv_author, rv_choice_alias,
    rv_choices, rv_command, rv_command_alias, rv_conflicts, rv_count, rv_default_value,
    rv_describe_choices, rv_display_name, rv_file, rv_fixed_width, rv_flag, rv_help_template,
    rv_help_width, rv_hidden, rv_hidden_command, rv_hide_choices, rv_hide_default, rv_ignore_case,
    rv_long_about, rv_nonzero, rv_number, rv_operand, rv_overrides, rv_path_hint, rv_positional,
    rv_range, rv_repeat, rv_require_command, rv_required, rv_required_unless, rv_requires,
    rv_short_only, rv_subcommand, rv_summary, rv_value, rv_visible_alias,
};
pub type Argument = definitions::rv_Argument;
pub type Command = definitions::rv_Command;

#[cfg(not(target_family = "wasm"))]
pub async fn rv_manpage(spec: Command) -> Result<String, String> {
    let command = spec.build()?;
    let mut bytes = Vec::new();
    clap_mangen::Man::new(command)
        .render(&mut bytes)
        .map_err(|error| error.to_string())?;
    String::from_utf8(bytes).map_err(|error| error.to_string())
}

pub async fn rv_completion(spec: Command, shell: String) -> Result<String, String> {
    let target = shell
        .parse::<clap_complete::Shell>()
        .map_err(|_| "expected bash, elvish, fish, powershell or zsh")?;
    let name = spec.p_name.clone();
    let mut command = spec.build()?;
    let mut bytes = Vec::new();
    clap_complete::generate(target, &mut command, name, &mut bytes);
    String::from_utf8(bytes).map_err(|e| e.to_string())
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.contains(|c: char| c.is_whitespace() || c.is_control() || c == '=')
}

impl Argument {
    fn build(self) -> Result<Arg, String> {
        let takes_value = !matches!(self.p_kind, Kind::v_Flag | Kind::v_Count);
        let mut arg = Arg::new(self.p_name.clone())
            .required(self.p_required)
            .hide(self.p_hidden);
        if self.p_short_only
            && (self.p_positional
                || self.p_short.is_empty()
                || !self.p_aliases.as_slice().is_empty()
                || !self.p_visible_aliases.as_slice().is_empty())
        {
            return Err(format!(
                "short-only option {} needs a short name and no long aliases",
                self.p_name
            ));
        }
        if !self.p_positional {
            if !self.p_short_only {
                arg = arg.long(self.p_name.clone());
            }
            arg = arg
                .aliases(self.p_aliases.into_vec())
                .visible_aliases(self.p_visible_aliases.into_vec());
            for alias in self.p_short_aliases.into_vec() {
                arg = arg.short_alias(alias.chars().next().ok_or("empty short alias")?);
            }
            for alias in self.p_visible_shorts.into_vec() {
                arg = arg.visible_short_alias(alias.chars().next().ok_or("empty short alias")?);
            }
            if let Some(short) = self.p_short.chars().next() {
                arg = arg.short(short);
            }
        }
        if !takes_value && (self.p_default.is_some() || self.p_repeat || self.p_hyphen) {
            return Err(format!("flag {} cannot take a value", self.p_name));
        }
        if !self.p_unless.as_slice().is_empty() {
            if self.p_required {
                return Err(format!(
                    "{} is both required and conditionally required",
                    self.p_name
                ));
            }
            arg = arg.required_unless_present_any(self.p_unless.into_vec());
        }
        if self.p_path_hint {
            if !matches!(self.p_kind, Kind::v_Path | Kind::v_Text) {
                return Err(format!(
                    "path hint requires a path or text for {}",
                    self.p_name
                ));
            }
            arg = arg.value_hint(clap::ValueHint::AnyPath);
        }
        if self.p_insensitive {
            if self.p_choices.as_slice().is_empty() {
                return Err(format!("ignore_case requires choices for {}", self.p_name));
            }
            arg = arg.ignore_case(true);
        }
        if !self.p_choices.as_slice().is_empty() && self.p_kind != Kind::v_Text {
            return Err(format!("choices require a text value for {}", self.p_name));
        }
        if self.p_nonzero && self.p_kind != Kind::v_Number {
            return Err(format!("nonzero requires a number for {}", self.p_name));
        }
        let bounds = self
            .p_range
            .map(|(low, high)| low.max(u64::from(self.p_nonzero))..=high);
        if let Some(range) = &bounds {
            if self.p_kind != Kind::v_Number || range.is_empty() {
                return Err(format!("invalid number range for {}", self.p_name));
            }
        }
        if !self.p_descriptions.as_slice().is_empty()
            && self.p_descriptions.len() != self.p_choices.len()
        {
            return Err(format!(
                "each choice for {} needs one description",
                self.p_name
            ));
        }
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
                if canonical.insert(key(choice), choice.clone()).is_some() {
                    return Err(format!("duplicate choice for {}", self.p_name));
                }
            }
            for (value, alias) in self.p_choice_aliases.as_slice() {
                if alias.is_empty()
                    || !self.p_choices.as_slice().contains(value)
                    || canonical.insert(key(alias), value.clone()).is_some()
                {
                    return Err(format!("invalid choice alias for {}", self.p_name));
                }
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
            if self.p_kind == Kind::v_Number && value.parse::<u64>().is_err()
                || self.p_nonzero && value.parse::<u64>() == Ok(0)
                || bounds
                    .as_ref()
                    .is_some_and(|r| value.parse::<u64>().is_ok_and(|n| !r.contains(&n)))
                || !self.p_choices.as_slice().is_empty()
                    && !canonical.contains_key(&key(&value))
                    && !self.p_choices.as_slice().iter().any(|choice| {
                        *choice == value
                            || self.p_insensitive && choice.eq_ignore_ascii_case(&value)
                    })
                || self.p_kind == Kind::v_Path && value.is_empty()
            {
                return Err(format!("invalid default for {}", self.p_name));
            }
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
        Ok(arg
            .conflicts_with_all(self.p_conflicts.into_vec())
            .overrides_with_all(self.p_overrides.into_vec()))
    }
}

impl Command {
    fn build(self) -> Result<clap::Command, String> {
        if !valid_name(&self.p_name) {
            return Err(format!("invalid command name {:?}", self.p_name));
        }
        if !(1..=4096).contains(&self.p_width) {
            return Err("expected a help width between 1 and 4096".into());
        }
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
        if self
            .p_aliases
            .as_slice()
            .iter()
            .any(|name| !valid_name(name))
        {
            return Err("invalid command alias".into());
        }
        cmd = cmd.aliases(self.p_aliases.into_vec());
        if let Some(name) = self.p_author {
            cmd = cmd.author(name);
        }
        if let Some(width) = self.p_fixed_width {
            if width > 4096 {
                return Err("expected a fixed help width between 0 and 4096".into());
            }
            cmd = cmd.term_width(width as usize);
        }
        let mut names = HashSet::new();
        let mut shorts = HashSet::from(['h']);
        if !self.p_version.is_empty() {
            shorts.insert('V');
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
            if self.p_children.as_slice().is_empty() {
                return Err("require_command needs at least one subcommand".into());
            }
            cmd = cmd.subcommand_required(true).arg_required_else_help(true);
        }
        let mut optional = false;
        let mut variadic = false;
        let mut long_names = HashSet::new();
        let args: Vec<_> = self.p_args.elements().collect();
        for arg in &args {
            names.insert(arg.p_name.clone());
            for name in std::iter::once(&arg.p_name)
                .chain(arg.p_aliases.as_slice())
                .chain(arg.p_visible_aliases.as_slice())
            {
                if !valid_name(name)
                    || name == "help"
                    || name == "version" && cmd.get_version().is_some()
                    || !long_names.insert(name.clone())
                {
                    return Err(format!("invalid or duplicate argument {name:?}"));
                }
            }
            for name in std::iter::once(&arg.p_short)
                .chain(arg.p_short_aliases.as_slice())
                .chain(arg.p_visible_shorts.as_slice())
            {
                if let Some(short) = name.chars().next() {
                    if name.chars().count() != 1
                        || !short.is_alphanumeric()
                        || !shorts.insert(short)
                    {
                        return Err(format!("invalid or duplicate short option {name:?}"));
                    }
                }
            }
            if arg.p_positional {
                if !arg.p_aliases.as_slice().is_empty()
                    || !arg.p_short_aliases.as_slice().is_empty()
                    || !arg.p_visible_aliases.as_slice().is_empty()
                    || !arg.p_visible_shorts.as_slice().is_empty()
                {
                    return Err("positional arguments cannot have aliases".into());
                }
                if variadic || optional && arg.p_required {
                    return Err("put required operands first and repeated operands last".into());
                }
                optional |= !arg.p_required;
                variadic |= arg.p_repeat;
            }
        }
        for arg in args {
            for other in arg
                .p_requires
                .as_slice()
                .iter()
                .chain(arg.p_conflicts.as_slice())
                .chain(arg.p_overrides.as_slice())
                .chain(arg.p_unless.as_slice())
            {
                if !names.contains(other) || *other == arg.p_name {
                    return Err(format!("invalid relation from {} to {other}", arg.p_name));
                }
            }
            cmd = cmd.arg(arg.build()?);
        }
        let mut children = HashSet::from(["help".to_owned()]);
        for child in self.p_children.into_vec() {
            for name in std::iter::once(&child.p_name).chain(child.p_aliases.as_slice()) {
                if !children.insert(name.clone()) {
                    return Err(format!("duplicate subcommand {name:?}"));
                }
            }
            cmd = cmd.subcommand(child.build()?);
        }
        Ok(cmd)
    }
}

pub type Matches = Arc<clap::ArgMatches>;

#[derive(Clone)]
pub struct Diagnostic {
    pub p_message: String,
    pub p_status: u64,
    pub p_stderr: bool,
}

fn parse(spec: Command, argv: impl IntoIterator<Item = PathBuf>) -> Result<Matches, Diagnostic> {
    let name = spec.p_name.clone();
    let command = spec.build().map_err(|e| Diagnostic {
        p_status: 2,
        p_stderr: true,
        p_message: format!("error: invalid command specification: {e}\n"),
    })?;
    command
        .try_get_matches_from(std::iter::once(PathBuf::from(name)).chain(argv))
        .map(Arc::new)
        .map_err(|err| Diagnostic {
            p_status: err.exit_code() as u64,
            p_stderr: err.use_stderr(),
            p_message: err.to_string(),
        })
}

pub async fn rv_parse(spec: Command, args: RvList<PathBuf>) -> Result<Matches, Diagnostic> {
    parse(spec, args.elements())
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
    let args = std::env::args_os().map(PathBuf::from);
    parse(spec, args.skip(1))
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
