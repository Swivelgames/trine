//! Map native launcher options to the input fields that consume them.
use crate::{
	NativePath, RegistrationError,
	action::validate_name,
	cli::{CliError, completion::Field},
};
use clap::{Arg, ArgMatches, Command, ValueHint, builder::OsStringValueParser};
use serde_json::Value;
use std::{collections::BTreeMap, ffi::OsString};

pub(crate) type RootPaths = BTreeMap<String, NativePath>;

pub(super) const JSON_ID: &str = "trine:json";

#[derive(Default)]
pub(super) struct RootOptions {
	paths: BTreeMap<String, PathOption>,
}

struct PathOption {
	field: String,
	help: String,
}

impl RootOptions {
	pub fn register_path(
		&mut self,
		long: &str,
		field: &str,
		help: &str,
	) -> Result<(), RegistrationError> {
		validate_name(long)?;
		if matches!(long, "help" | "version" | "json")
			|| self.paths.contains_key(long)
			|| field.is_empty()
			|| self.paths.values().any(|option| option.field == field)
		{
			return Err(RegistrationError(format!(
				"invalid or duplicate root option --{long} for {field:?}"
			)));
		}

		self.paths.insert(
			long.into(),
			PathOption {
				field: field.into(),
				help: help.into(),
			},
		);
		Ok(())
	}

	pub fn command(&self, mut command: Command) -> Command {
		for (long, option) in &self.paths {
			command = command.arg(
				Arg::new(path_id(long))
					.long(long.clone())
					.help(option.help.clone())
					.value_name("PATH")
					.value_hint(ValueHint::DirPath)
					.value_parser(OsStringValueParser::new())
					.add(Field {
						name: option.field.clone(),
						group: None,
						repeated: false,
						assigned: None,
						root: true,
					}),
			);
		}
		command
	}

	pub fn read(&self, matches: &ArgMatches) -> Result<RootPaths, CliError> {
		self.paths
			.iter()
			.filter_map(|(long, option)| {
				let path = matches.get_one::<OsString>(&path_id(long))?;
				let path =
					NativePath::new(path).map_err(|error| CliError(format!("--{long}: {error}")));
				Some(path.map(|path| (option.field.clone(), path)))
			})
			.collect()
	}

	pub fn long_name<'a>(&'a self, field: &'a str) -> &'a str {
		self.paths
			.iter()
			.find(|(_, option)| option.field == field)
			.map_or(field, |(long, _)| long)
	}
}

fn path_id(long: &str) -> String {
	format!("trine:root:{long}")
}

/// Apply defaults only to fields exposed on the input projection being decoded.
pub(super) fn apply(paths: &RootPaths, schema: &Value, mut input: Value) -> Value {
	if let Some(object) = input.as_object_mut() {
		for (field, path) in paths {
			if schema
				.get("properties")
				.is_some_and(|properties| properties.get(field).is_some())
			{
				object.entry(field.clone()).or_insert_with(|| {
					serde_json::to_value(path).expect("native path serialization is infallible")
				});
			}
		}
	}
	input
}
