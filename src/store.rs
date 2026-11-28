use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone)]
pub enum Value {
	String(String),
	List(Vec<String>),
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

	pub fn rpush(&self, key: String, values: Vec<String>) -> Option<usize> {
		let mut data = self.data.lock().unwrap();

		let entry = data.entry(key).or_insert_with(|| Data {
			value: Value::List(Vec::new()),
			expires: None,
		});

		let Value::List(items) = &mut entry.value else {
			return None;
		};

		items.extend(values);
		Some(items.len())
	}

	pub fn list_size(&self, key: &str) -> Option<usize> {
		let data = self.data.lock().unwrap();
		let map = data.get(key)?;

		let Value::List(items) = &map.value else {
			return None;
		};

		Some(items.len())
	}

	pub fn read_list<R>(&self, key: &str, work: impl FnOnce(&[String]) -> R) -> Option<R> {
		let data = self.data.lock().unwrap();
		let map = data.get(key)?;

		let Value::List(items) = &map.value else {
			return None;
		};

		Some(work(items))
	}
}
