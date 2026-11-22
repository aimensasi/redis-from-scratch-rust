use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

use codecrafters_redis::parser::{ParseError, parse_command};

#[derive(Clone)]
struct Store {
	data: Arc<Mutex<HashMap<String, String>>>,
}

impl Store {
	fn new() -> Self {
		Store {
			data: Arc::new(Mutex::new(HashMap::new())),
		}
	}

	fn set(&self, key: String, value: String) {
		let mut data = self.data.lock().unwrap();

		data.insert(key, value);
	}

	fn get(&self, key: &str) -> Option<String> {
		let data = self.data.lock().unwrap();

		return data.get(key).cloned();
	}
}

fn main() {
	let store = Store::new();
	let listener = TcpListener::bind("127.0.0.1:6379").expect("failed to bind 127.0.0.1:6379");

	for stream in listener.incoming() {
		match stream {
			Ok(stream) => {
				println!("accepted new connection");
				let store = store.clone();

				thread::spawn(move || {
					if let Err(e) = handle_connection(stream, store) {
						eprintln!("Connection Handler Failed {}", e);
					}
				});
			}
			Err(e) => {
				eprintln!("connection refused: {}", e);
			}
		}
	}
}

fn handle_connection(mut stream: TcpStream, store: Store) -> io::Result<()> {
	let mut scoop = [0u8; 512];
	let mut bag: Vec<u8> = Vec::new();

	loop {
		let count = stream.read(&mut scoop)?;
		if count == 0 {
			println!("Client Disconnected");
			break Ok(());
		}

		bag.extend_from_slice(&scoop[..count]);

		match parse_command(&bag) {
			Ok((args, content_end)) => {
				let command = args[0].to_uppercase();

				match command.as_str() {
					"PING" => stream.write_all(b"+PONG\r\n")?,
					"ECHO" => match args.get(1) {
						Some(arg) => {
							let len = arg.len();
							stream.write_all(format!("${}\r\n{}\r\n", len, arg).as_bytes())?
						}
						None => {
							stream.write_all(
								format!(
									"-ERR {}\r\n",
									"wrong number of arguments for 'echo' command"
								)
								.as_bytes(),
							)?;
						}
					},
					"SET" => handle_set_command(&stream, &store, args)?,
					"GET" => handle_get_command(&stream, &store, args)?,
					_ => stream.write_all(format!("-ERR {}\r\n", "Invalid Command").as_bytes())?,
				}

				bag.drain(..content_end);
			}
			Err(ParseError::Invalid(e)) => {
				stream.write_all(format!("-ERR {}\r\n", e).as_bytes())?;
				return Ok(());
			}
			Err(ParseError::InComplete) => {}
		}
	}
}

fn handle_set_command(mut stream: &TcpStream, store: &Store, args: Vec<&str>) -> io::Result<()> {
	let Some(key) = args.get(1) else {
		stream.write_all(format!("-ERR {}\r\n", "Missing Key argument").as_bytes())?;
		return Ok(());
	};

	let Some(value) = args.get(2) else {
		stream.write_all(format!("-ERR {}\r\n", "Missing value argument").as_bytes())?;
		return Ok(());
	};

	store.set(key.to_string(), value.to_string());

	stream.write_all(b"+OK\r\n")?;

	return Ok(());
}

fn handle_get_command(mut stream: &TcpStream, store: &Store, args: Vec<&str>) -> io::Result<()> {
	let Some(key) = args.get(1) else {
		stream.write_all(format!("-ERR {}\r\n", "Missing Key argument").as_bytes())?;
		return Ok(());
	};

	match store.get(key) {
		Some(value) => stream.write_all(format!("${}\r\n{}\r\n", value.len(), value).as_bytes())?,
		None => stream.write_all(b"$-1\r\n")?,
	};

	return Ok(());
}
