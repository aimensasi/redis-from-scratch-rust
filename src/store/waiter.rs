use std::{
	collections::{HashMap, VecDeque},
	sync::mpsc::{self, Receiver, Sender},
};

type WaitingSender<T> = VecDeque<Sender<T>>;
type WaitingValue<T> = HashMap<String, WaitingSender<T>>;

#[derive(Default)]
pub(super) struct Waiter<T> {
	waiting: WaitingValue<T>,
}
impl<T> Waiter<T> {
	pub(super) fn register(&mut self, topic: String) -> Receiver<T> {
		let (sender, receiver) = mpsc::channel::<T>();
		self.waiting.entry(topic).or_default().push_back(sender);

		receiver
	}

	pub(super) fn topic_mut(&mut self, topic: &str) -> Option<&mut WaitingSender<T>> {
		self.waiting.get_mut(topic)
	}
}
