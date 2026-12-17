//! Typed result encoding and completion policy shared by both CLI presentations.
use super::{capture_view::CaptureView, policy_view::PolicyView};
use crate::structured::{PayloadMapper, serde_payload};
use serde::Serialize;
use serde_json::Value;
use std::sync::{Arc, Mutex};

pub(super) type ExitPolicy<O, E> = dyn Fn(&Result<O, E>) -> u8 + Send + Sync;

pub(crate) struct JsonProjection<O, E> {
	pub(super) exit: Arc<ExitPolicy<O, E>>,
	pub(super) encode: Arc<PayloadMapper<O, E>>,
}

impl<O, E> Clone for JsonProjection<O, E> {
	fn clone(&self) -> Self {
		Self {
			exit: self.exit.clone(),
			encode: self.encode.clone(),
		}
	}
}

impl<O: Serialize + 'static, E: Serialize + 'static> JsonProjection<O, E> {
	pub(crate) fn new(
		exit: impl Fn(&Result<O, E>) -> u8 + Send + Sync + 'static,
		mapper: Option<Arc<PayloadMapper<O, E>>>,
	) -> Self {
		Self {
			exit: Arc::new(exit),
			encode: mapper.unwrap_or_else(|| Arc::new(serde_payload)),
		}
	}
}

impl<O, E> JsonProjection<O, E> {
	pub(crate) fn human<V>(&self, view: V) -> PolicyView<V, O, E> {
		PolicyView {
			view,
			exit: self.exit.clone(),
		}
	}

	pub(crate) fn capture(&self, result: Arc<Mutex<Option<Value>>>) -> CaptureView<O, E> {
		CaptureView {
			projection: self.clone(),
			result,
		}
	}
}
