use crate::{
	cmd::{
		blpop::BlPop,
		echo::Echo,
		get::Get,
		len::Len,
		lpop::LPop,
		lrange::LRange,
		ping::Ping,
		push::{Push, PushSide},
		set::Set,
		type_cmd::TypeCmd,
		xadd::Xadd,
		xrange::XRange,
		xread::XRead,
	},
	resp::encoder::Reply,
	store::Store,
};

mod blpop;
mod echo;
mod get;
mod len;
mod lpop;
mod lrange;
mod ping;
mod push;
mod set;
mod stream_reply;
mod type_cmd;
mod xadd;
mod xrange;
mod xread;

pub struct Command;

impl Command {
	pub fn run(store: &Store, args: Vec<String>) -> Reply {
		let mut args = args.into_iter();
		let Some(arg) = args.next() else {
			return Reply::err("invalid command");
		};
		let command = arg.to_lowercase();

		match command.as_str() {
			"ping" => Ping::run(),
			"echo" => Echo::run(&mut args),
			"set" => Set::run(store, &mut args),
			"get" => Get::run(store, &mut args),
			"rpush" => Push::run(store, &mut args, PushSide::Right),
			"lpush" => Push::run(store, &mut args, PushSide::Left),
			"lrange" => LRange::run(store, &mut args),
			"llen" => Len::run(store, &mut args),
			"lpop" => LPop::run(store, &mut args),
			"blpop" => BlPop::run(store, &mut args),
			"type" => TypeCmd::run(store, &mut args),
			"xadd" => Xadd::run(store, &mut args),
			"xrange" => XRange::run(store, &mut args),
			"xread" => XRead::run(store, &mut args),
			_ => Reply::err(format!("unknown command {}", command)),
		}
	}
}
