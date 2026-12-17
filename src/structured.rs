//! Structured views and result bindings for in-process calls and live RPC and MCP hosts.
//!
//! Use [`StructuredBinding::serde`] to serialize a handler's returned value.
//! For an in-process invocation, inspect [`Transcript::terminal`] alongside
//! [`StructuredReport::execution`](crate::application::StructuredReport::execution).
//! Live hosts translate the same payload into their protocol's response.
//! The [results and failures guide](crate::guides::results_and_failures) follows a
//! domain rejection through both protocols and shows how to diagnose a failed write.

mod binding;
mod context;
mod guarded_view;
mod payload;
mod serde_view;

pub use binding::StructuredBinding;
pub use context::StructuredContext;
pub use payload::{Payload, Transcript};

pub(crate) use context::{Destination, LiveSink, ProgressSink, SendFuture};
pub(crate) use guarded_view::GuardedView;

pub(crate) type PayloadMapper<O, E> =
	dyn Fn(&Result<O, E>) -> Result<serde_json::Value, crate::error::Failure> + Send + Sync;

pub(crate) fn serde_payload<O: serde::Serialize, E: serde::Serialize>(
	outcome: &Result<O, E>,
) -> Result<serde_json::Value, crate::error::Failure> {
	match outcome {
		Ok(value) => serde_json::to_value(value),
		Err(error) => serde_json::to_value(error),
	}
	.map_err(|error| crate::error::Failure::new(crate::error::FailureKind::EncodingFailed, error))
}
