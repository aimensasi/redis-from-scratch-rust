use std::{collections::VecDeque, time::Instant};

use crate::stream::Stream;

pub(super) enum EntryValue {
	List(EntryList),
	String(String),
	Stream(Stream),
}
pub(super) type EntryList = VecDeque<Box<str>>;

pub(super) struct Entry {
	value: EntryValue,
	expires_at: Option<Instant>,
}

impl Entry {
	pub(super) fn new_string(value: String, expires_at: Option<Instant>) -> Self {
		Self {
			value: EntryValue::String(value),
			expires_at,
		}
	}

	pub(super) fn empty_list() -> Self {
		Self {
			value: EntryValue::List(VecDeque::new()),
			expires_at: None,
		}
	}

	pub(super) fn empty_stream() -> Self {
		Self {
			value: EntryValue::Stream(Stream::new()),
			expires_at: None,
		}
	}

	pub(super) fn is_expired(&self) -> bool {
		self
			.expires_at
			.is_some_and(|deadline| Instant::now() >= deadline)
	}

	pub(super) fn value(&self) -> &EntryValue {
		&self.value
	}

	pub(super) fn value_mut(&mut self) -> &mut EntryValue {
		&mut self.value
	}
}

impl EntryValue {
	pub(super) fn as_list(&self) -> Option<&EntryList> {
		match self {
			EntryValue::List(value) => Some(value),
			_ => None,
		}
	}

	pub(super) fn as_list_mut(&mut self) -> Option<&mut EntryList> {
		match self {
			EntryValue::List(value) => Some(value),
			_ => None,
		}
	}

	pub(super) fn as_string(&self) -> Option<&String> {
		match self {
			EntryValue::String(value) => Some(value),
			_ => None,
		}
	}

	pub(super) fn as_stream_mut(&mut self) -> Option<&mut Stream> {
		match self {
			EntryValue::Stream(value) => Some(value),
			_ => None,
		}
	}

	pub(super) fn as_stream(&self) -> Option<&Stream> {
		match self {
			EntryValue::Stream(value) => Some(value),
			_ => None,
		}
	}
}
