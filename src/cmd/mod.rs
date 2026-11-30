use crate::{
	cmd::{
		echo::Echo,
		get::Get,
		lrange::LRange,
		ping::Ping,
		push::{Push, PushSide},
		set::Set,
	},
	resp::encoder::Reply,
	store::Store,
};

mod echo;
mod get;
mod lrange;
mod ping;
mod push;
mod set;

pub struct Command;

impl Command {
	pub fn run(store: &Store, args: Vec<String>) -> Reply {
		let mut iter_args = args.into_iter();
		let Some(arg) = iter_args.next() else {
			return Reply::err("invalid command");
		};
		let command = arg.to_lowercase();

		match command.as_str() {
			"ping" => Ping::run(),
			"echo" => Echo::run(&mut iter_args),
			"set" => Set::run(store, &mut iter_args),
			"get" => Get::run(store, &mut iter_args),
			"rpush" => Push::run(store, &mut iter_args, PushSide::Right),
			"lpush" => Push::run(store, &mut iter_args, PushSide::Left),
			"lrange" => LRange::run(store, &mut iter_args),
			_ => Reply::err(format!("unknown command {}", command)),
		}
	}
}
