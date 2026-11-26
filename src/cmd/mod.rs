use crate::{
	cmd::{echo::Echo, get::Get, ping::Ping, set::Set},
	resp::encoder::Reply,
	store::Store,
};

mod echo;
mod get;
mod ping;
mod set;

pub struct Command;

impl Command {
	pub fn run(store: &Store, args: Vec<String>) -> Reply {
		let mut iter_args = args.into_iter();
		let Some(arg) = iter_args.next() else {
			return Reply::Error("invalid command".into());
		};
		let command = arg.to_lowercase();

		match command.as_str() {
			"ping" => Ping::run(),
			"echo" => Echo::run(&mut iter_args),
			"set" => Set::run(store, &mut iter_args),
			"get" => Get::run(store, &mut iter_args),
			_ => Reply::Error(format!("unknown command {}", command)),
		}
	}
}
