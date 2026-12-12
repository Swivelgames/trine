//! Recognize presentation options without interpreting native action values.
use std::ffi::OsString;

/// Used to render parse failures before a complete Clap match is available.
/// Values after `--`, and values embedded in `--option=value`, are never options.
pub fn json_requested(arguments: &[OsString]) -> bool {
	arguments
		.iter()
		.skip(1)
		.take_while(|argument| *argument != "--")
		.any(|argument| argument == "--json")
}
