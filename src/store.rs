use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone)]
pub enum Value {
	String(String),
	List(VecDeque<Box<str>>),
}

impl Value {
	fn as_list(&self) -> Option<&VecDeque<Box<str>>> {
		match self {
			Value::List(value) => Some(value),
			_ => None,
		}
	}

	fn as_list_mut(&mut self) -> Option<&mut VecDeque<Box<str>>> {
		match self {
			Value::List(value) => Some(value),
			_ => None,
		}
	}
}

#[derive(Clone)]
struct Data {
	value: Value,
	expires: Option<Instant>,
}

#[derive(Clone, Default)]
pub struct Store {
	data: Arc<Mutex<HashMap<String, Data>>>,
}

impl Store {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn set(&self, key: String, value: Value, expires: Option<Instant>) {
		let mut data = self.data.lock().unwrap();

		let data_obj = Data { value, expires };

		data.insert(key, data_obj);
	}

	pub fn get(&self, key: &str) -> Option<Value> {
		let mut data = self.data.lock().unwrap();
		let value = data.get(key).cloned()?;

		if value
			.expires
			.is_some_and(|deadline| Instant::now() >= deadline)
		{
			data.remove(key);
			return None;
		}

		Some(value.value)
	}

	pub fn list<R>(&self, key: &str, work: impl FnOnce(&VecDeque<Box<str>>) -> R) -> Option<R> {
		let data = self.data.lock().unwrap();

		data.get(key)?.value.as_list().map(work)
	}

	pub fn list_mut_or_default<R>(
		&self,
		key: String,
		work: impl FnOnce(&mut VecDeque<Box<str>>) -> R,
	) -> Option<R> {
		let mut data = self.data.lock().unwrap();
		let entry = data.entry(key).or_insert_with(|| Data {
			value: Value::List(VecDeque::new()),
			expires: None,
		});

		entry.value.as_list_mut().map(work)
	}

	pub fn list_mut<R>(
		&self,
		key: &str,
		work: impl FnOnce(&mut VecDeque<Box<str>>) -> R,
	) -> Option<R> {
		let mut data = self.data.lock().unwrap();
		let entry = data.get_mut(key)?;

		let items = entry.value.as_list_mut()?;
		let result = work(items);

		if items.is_empty() {
			data.remove(key);
		}

		Some(result)
	}
}
