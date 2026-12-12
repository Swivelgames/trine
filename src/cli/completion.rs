//! Dynamic completion from the same command tree used for ordinary parsing.
mod bash_input;
mod context;
mod input;
mod provider;
mod scan;
mod shell;

use clap::{Arg, Command};
pub use clap_complete::Shell;
use clap_complete::engine::{
	ArgValueCompleter, CompletionCandidate, PathCompleter, ValueCompleter,
};
pub use context::{Context, OptionValue};
pub use input::Group;
pub(crate) use input::{Field, GroupField};
pub use provider::Candidate;
pub(crate) use provider::Provider;
use std::{ffi::OsString, io, path::Path, sync::Arc};

/// Complete partial input without preparing an action or constructing a view.
pub fn complete(command: Command, context: Context) -> io::Result<Vec<OsString>> {
	Ok(candidates(command, context, false)?
		.into_iter()
		.map(|candidate| candidate.get_value().to_owned())
		.collect())
}

fn candidates(
	mut command: Command,
	mut context: Context,
	group_domains_first: bool,
) -> io::Result<Vec<CompletionCandidate>> {
	if context.index >= context.arguments.len() {
		return Ok(Vec::new());
	}

	command.build();
	context.input = Some(scan::read(&command, &context));
	let excluded = context
		.input
		.as_ref()
		.expect("just parsed")
		.excluded
		.clone();
	let context = Arc::new(context);
	let mut groups = Vec::new();
	let mut command = prepare(command, &context, &mut groups);
	command.build();
	let mut candidates = clap_complete::engine::complete(
		&mut command,
		context.arguments.clone(),
		context.index,
		Some(&context.cwd),
	)?;

	candidates.retain(|candidate| !candidate.get_id().is_some_and(|id| excluded.contains(id)));
	if group_domains_first {
		candidates.sort_by_key(|candidate| {
			!candidate
				.get_tag()
				.is_some_and(|tag| groups.contains(&tag.to_string()))
		});
	}

	Ok(candidates)
}

fn prepare(command: Command, context: &Arc<Context>, groups: &mut Vec<String>) -> Command {
	command
		.mut_args(|argument| {
			let Some(provider) = argument.get::<Provider>().cloned() else {
				return default_path_completion(argument, context);
			};

			if let Some(group) = &provider.group {
				groups.push(group.clone());
			}

			let context = context.clone();
			argument.add(ArgValueCompleter::new(move |current: &std::ffi::OsStr| {
				provider
					.suggest(&context, current)
					.into_iter()
					.map(|candidate| {
						CompletionCandidate::new(candidate.value)
							.help(candidate.description.map(Into::into))
							.tag(provider.group.clone().map(Into::into))
					})
					.collect()
			}))
		})
		.mut_subcommands(|command| prepare(command, context, groups))
}

fn default_path_completion(argument: Arg, context: &Arc<Context>) -> Arg {
	if !context.slash_paths
		|| argument.get::<Field>().is_none()
		|| argument.get::<ArgValueCompleter>().is_some()
	{
		return argument;
	}

	let paths = match argument.get_value_hint() {
		clap::ValueHint::AnyPath => PathCompleter::any(),
		clap::ValueHint::DirPath => PathCompleter::dir(),
		_ => return argument,
	};
	let context = context.clone();
	let paths = paths.current_dir(&context.cwd);
	argument.add(ArgValueCompleter::new(move |current: &std::ffi::OsStr| {
		paths
			.complete(current)
			.into_iter()
			.map(|path| {
				let value = context.filesystem_candidate(path.get_value().to_owned());
				CompletionCandidate::new(value).hide(path.is_hide_set())
			})
			.collect()
	}))
}

/// Whether this is a shell's private query, before ordinary argument validation.
pub fn requested() -> bool {
	std::env::var_os(shell::VARIABLE).is_some()
}

/// Reply to an installed completion script. Errors are intentionally quiet at the host.
pub fn respond(command: Command, arguments: Vec<OsString>, cwd: &Path) -> io::Result<Vec<u8>> {
	respond_with(arguments, cwd, |_, _| command)
}

/// Select the command tree after shell decoding and before argument matching.
/// Words include the executable at index zero. The cursor indexes the word being
/// edited, which contains its prefix up to the cursor; later words remain available.
pub fn respond_with(
	arguments: Vec<OsString>,
	cwd: &Path,
	select_command: impl FnOnce(&[OsString], usize) -> Command,
) -> io::Result<Vec<u8>> {
	shell::respond(arguments, cwd, select_command)
}

/// Generate registration only; shell configuration is never changed.
pub fn generate(command: &mut Command, shell: Shell) -> Vec<u8> {
	shell::registration(command.get_name(), shell)
}
