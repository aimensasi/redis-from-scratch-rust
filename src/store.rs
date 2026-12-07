use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use crate::stream::Stream;

#[derive(Clone, Default)]
pub struct Store {
	shared: Arc<Shared>,
}

impl Store {
	pub fn new() -> Self {
		Self::default()
	}

	fn aquire_state_lock(&self) -> MutexGuard<'_, State> {
		self.shared.state.lock().expect("Unable to aquire lock")
	}

	pub fn set(&self, key: String, value: String, expires_at: Option<Instant>) {
		let mut state = self.aquire_state_lock();

		let entry = Entry {
			value: EntryValue::String(value),
			expires_at,
		};

		state.entries.insert(key, entry);
	}

	pub fn get(&self, key: &str) -> Option<String> {
		let mut state = self.aquire_state_lock();
		let entry = state.entries.get(key)?;

		let expires_at = entry.expires_at;

		if expires_at.is_some_and(|deadline| Instant::now() >= deadline) {
			state.entries.remove(key);
			return None;
		}

		entry.value.as_string().cloned()
	}

	pub fn list<R>(&self, key: &str, work: impl FnOnce(&EntryList) -> R) -> Option<R> {
		let state = self.aquire_state_lock();

		state.entries.get(key)?.value.as_list().map(work)
	}

	pub fn list_mut_or_default<R>(
		&self,
		key: String,
		work: impl FnOnce(&mut EntryList) -> R,
	) -> Option<R> {
		let mut state = self.aquire_state_lock();
		let entry = state.entries.entry(key.clone()).or_insert_with(|| Entry {
			value: EntryValue::List(VecDeque::new()),
			expires_at: None,
		});

		let items = entry.value.as_list_mut()?;
		let result = work(items);

		state.notify_pending_queue(&key);

		Some(result)
	}

	pub fn list_mut<R>(&self, key: &str, work: impl FnOnce(&mut EntryList) -> R) -> Option<R> {
		let mut state = self.aquire_state_lock();
		let entry = state.entries.get_mut(key)?;

		let items = entry.value.as_list_mut()?;
		let result = work(items);

		if items.is_empty() {
			state.entries.remove(key);
		}

		Some(result)
	}

	pub fn pop_front_or_wait(&self, key: String) -> QueueStatus {
		let mut state = self.aquire_state_lock();
		let entry = state.entries.get_mut(key.as_str());

		let status = match entry {
			Some(Entry {
				value: EntryValue::List(list),
				..
			}) if !list.is_empty() => QueueStatus::Ready(list.pop_front().unwrap().to_string()),
			Some(Entry {
				value: EntryValue::String(_),
				..
			}) => QueueStatus::Null,
			_ => QueueStatus::Empty,
		};

		if !matches!(status, QueueStatus::Empty) {
			return status;
		}

		let (sender, receiver) = mpsc::channel::<String>();
		state.queue.entry(key).or_default().push_back(sender);

		QueueStatus::Waiting(receiver)
	}

	pub fn get_stored_type(&self, key: &str) -> Option<String> {
		let mut state = self.aquire_state_lock();
		let entry = state.entries.get(key)?;

		let expires_at = entry.expires_at;

		if expires_at.is_some_and(|deadline| Instant::now() >= deadline) {
			state.entries.remove(key);
			return None;
		}

		match entry.value {
			EntryValue::String(_) => Some("string".into()),
			EntryValue::List(_) => Some("list".into()),
			EntryValue::Stream(_) => Some("stream".into()),
		}
	}

	pub fn stream_mut_or_default<R>(
		&self,
		key: String,
		work: impl FnOnce(&mut Stream) -> R,
	) -> Option<R> {
		let mut state = self.aquire_state_lock();

		let entry = state.entries.entry(key).or_insert_with(|| Entry {
			value: EntryValue::Stream(Stream::new()),
			expires_at: None,
		});

		entry.value.as_stream_mut().map(work)
	}

	pub fn stream<R>(&self, key: &str, work: impl FnOnce(&Stream) -> R) -> Option<R> {
		let state = self.aquire_state_lock();

		state.entries.get(key)?.value.as_stream().map(work)
	}
}

pub enum QueueStatus {
	Ready(String),
	Waiting(Receiver<String>),
	Null,
	Empty,
}

#[derive(Default)]
struct Shared {
	state: Mutex<State>,
}

#[derive(Default)]
struct State {
	entries: HashMap<String, Entry>,

	queue: HashMap<String, QueueSenderList>,
}

impl State {
	fn notify_pending_queue(&mut self, key: &str) -> Option<()> {
		let items = self.entries.get_mut(key)?.value.as_list_mut()?;

		if let Some(queue) = self.queue.get_mut(key) {
			while let Some(sender) = queue.pop_front() {
				let Some(value) = items.pop_front() else {
					queue.push_front(sender);
					break;
				};

				if let Err(failed) = sender.send(value.into_string()) {
					items.push_front(failed.0.into_boxed_str());
				}
			}
		}

		Some(())
	}
}

struct Entry {
	value: EntryValue,
	expires_at: Option<Instant>,
}

type QueueSenderList = VecDeque<Sender<String>>;

type EntryList = VecDeque<Box<str>>;

enum EntryValue {
	List(EntryList),
	String(String),
	Stream(Stream),
}

impl EntryValue {
	fn as_list(&self) -> Option<&EntryList> {
		match self {
			EntryValue::List(value) => Some(value),
			_ => None,
		}
	}

	fn as_list_mut(&mut self) -> Option<&mut EntryList> {
		match self {
			EntryValue::List(value) => Some(value),
			_ => None,
		}
	}

	fn as_string(&self) -> Option<&String> {
		match self {
			EntryValue::String(value) => Some(value),
			_ => None,
		}
	}

	fn as_stream_mut(&mut self) -> Option<&mut Stream> {
		match self {
			EntryValue::Stream(value) => Some(value),
			_ => None,
		}
	}

	fn as_stream(&self) -> Option<&Stream> {
		match self {
			EntryValue::Stream(value) => Some(value),
			_ => None,
		}
	}
}
