//! Default serialization of typed results and optional progress.

use super::{Payload, PayloadMapper, StructuredContext};
use crate::{error::Failure, view::View};
use serde_json::Value;
use std::sync::Arc;

pub(super) type Mapper<P> = dyn Fn(P) -> Result<Value, Failure> + Send + Sync;

pub(super) struct SerdeView<O, E, P> {
	context: StructuredContext,
	mapper: Option<Arc<Mapper<P>>>,
	payload: Arc<PayloadMapper<O, E>>,
}

impl<O, E, P> SerdeView<O, E, P> {
	pub(super) fn new(
		context: StructuredContext,
		payload: Arc<PayloadMapper<O, E>>,
		mapper: Option<Arc<Mapper<P>>>,
	) -> Self {
		Self {
			context,
			mapper,
			payload,
		}
	}
}

impl<O: Sync, E: Sync, P: Send + 'static> View<O, E, P> for SerdeView<O, E, P> {
	type Completion = ();
	type Error = Failure;

	async fn progress(&mut self, event: P) -> Result<(), Failure> {
		if let Some(mapper) = &self.mapper {
			self.context.progress(mapper(event)?).await?;
		}
		Ok(())
	}

	async fn finish(&mut self, outcome: &Result<O, E>) -> Result<(), Failure> {
		let value = (self.payload)(outcome)?;
		let payload = match outcome {
			Ok(_) => Payload::Success(value),
			Err(_) => Payload::DomainFailure(value),
		};

		self.context.terminal(payload).await
	}
}
