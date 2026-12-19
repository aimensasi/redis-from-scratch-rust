use std::collections::HashMap;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
mod entry;
mod waiter;
use crate::store::entry::{Entry, EntryList, EntryValue};
use crate::store::waiter::Waiter;
use crate::stream::Stream;

#[derive(Clone, Default)]
pub struct Store {
	shared: Arc<Shared>,
}
#[derive(Default)]
struct Shared {
	state: Mutex<State>,
}
#[derive(Default)]
struct State {
	entries: HashMap<String, Entry>,
	list_waiters: Waiter<String>,
	stream_waiters: Waiter<()>,
}

pub enum ListWaiterStatus {
	Ready(String),
	Waiting(Receiver<String>),
	Null,
	Empty,
}

pub enum StreamWaiterStatus<R> {
	Ready(R),
	TimeoutError,
	WrongType,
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

		let entry = Entry::new_string(value, expires_at);

		state.entries.insert(key, entry);
	}

	pub fn get(&self, key: &str) -> Option<String> {
		let mut state = self.aquire_state_lock();
		let entry = state.entries.get(key)?;

		if entry.is_expired() {
			state.entries.remove(key);
			return None;
		}

		entry.value().as_string().cloned()
	}

	pub fn list<R>(&self, key: &str, work: impl FnOnce(&EntryList) -> R) -> Option<R> {
		let state = self.aquire_state_lock();

		state.entries.get(key)?.value().as_list().map(work)
	}

	pub fn list_mut_or_default<R>(
		&self,
		key: String,
		work: impl FnOnce(&mut EntryList) -> R,
	) -> Option<R> {
		let mut state = self.aquire_state_lock();
		let entry = state
			.entries
			.entry(key.clone())
			.or_insert_with(Entry::empty_list);

		let items = entry.value_mut().as_list_mut()?;
		let result = work(items);

		state.hand_off_to_list_waiter(&key);

		Some(result)
	}

	pub fn list_mut<R>(&self, key: &str, work: impl FnOnce(&mut EntryList) -> R) -> Option<R> {
		let mut state = self.aquire_state_lock();
		let entry = state.entries.get_mut(key)?;

		let items = entry.value_mut().as_list_mut()?;
		let result = work(items);

		if items.is_empty() {
			state.entries.remove(key);
		} else {
			state.hand_off_to_list_waiter(key);
		}

		Some(result)
	}

	pub fn pop_front_or_wait(&self, key: String) -> ListWaiterStatus {
		let mut state = self.aquire_state_lock();
		let entry = state.entries.get_mut(key.as_str());

		let status = match entry.map(Entry::value_mut) {
			Some(EntryValue::List(list)) if !list.is_empty() => {
				ListWaiterStatus::Ready(list.pop_front().unwrap().to_string())
			}
			Some(EntryValue::String(_) | EntryValue::Stream(_)) => ListWaiterStatus::Null,
			_ => ListWaiterStatus::Empty,
		};

		if !matches!(status, ListWaiterStatus::Empty) {
			return status;
		}

		let receiver = state.list_waiters.register(key);
		ListWaiterStatus::Waiting(receiver)
	}

	pub fn get_stored_type(&self, key: &str) -> Option<String> {
		let mut state = self.aquire_state_lock();
		let entry = state.entries.get(key)?;

		if entry.is_expired() {
			state.entries.remove(key);
			return None;
		}

		match entry.value() {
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

		let entry = state
			.entries
			.entry(key.clone())
			.or_insert_with(Entry::empty_stream);

		let result = entry.value_mut().as_stream_mut().map(work);

		state.wake_up_stream_waiter(&key);

		result
	}

	pub fn stream<R>(&self, key: &str, work: impl FnOnce(&Stream) -> R) -> Option<R> {
		let state = self.aquire_state_lock();

		state.entries.get(key)?.value().as_stream().map(work)
	}

	pub fn stream_or_wait<R>(
		&self,
		key: &str,
		timeout: Option<u64>,
		mut work: impl FnMut(&Stream) -> Option<R>,
	) -> StreamWaiterStatus<R> {
		let state = self.aquire_state_lock();

		let Some(entry) = state.entries.get(key) else {
			return self.wait_for_stream(state, key, timeout, work);
		};

		let Some(stream) = entry.value().as_stream() else {
			return StreamWaiterStatus::WrongType; // need to throw an error for wrong type
		};

		if let Some(result) = work(stream) {
			return StreamWaiterStatus::Ready(result);
		}

		self.wait_for_stream(state, key, timeout, work)
	}

	fn wait_for_stream<R>(
		&self,
		mut state: MutexGuard<'_, State>,
		key: &str,
		timeout: Option<u64>,
		work: impl FnMut(&Stream) -> Option<R>,
	) -> StreamWaiterStatus<R> {
		let receiver = state.stream_waiters.register(key.to_string());
		drop(state);

		let is_success = match timeout {
			Some(timeout) if timeout > 0 => receiver
				.recv_timeout(Duration::from_millis(timeout))
				.is_ok(),
			_ => receiver.recv().is_ok(),
		};

		if !is_success {
			return StreamWaiterStatus::TimeoutError;
		}

		self.stream_or_wait(key, timeout, work)
	}
}

impl State {
	fn hand_off_to_list_waiter(&mut self, key: &str) -> Option<()> {
		let items = self.entries.get_mut(key)?.value_mut().as_list_mut()?;

		if let Some(queue) = self.list_waiters.topic_mut(key) {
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

	fn wake_up_stream_waiter(&mut self, key: &str) -> Option<()> {
		let items = self.entries.get(key)?.value().as_stream()?;

		if let Some(queue) = self.stream_waiters.topic_mut(key) {
			while let Some(sender) = queue.pop_front() {
				if items.is_empty() {
					queue.push_front(sender);
					break;
				}

				let _ = sender.send(());
			}
		}

		Some(())
	}
}
