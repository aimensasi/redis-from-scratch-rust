use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn main() {
	let listener = TcpListener::bind("127.0.0.1:6379").expect("failed to bind 127.0.0.1:6379");

	for stream in listener.incoming() {
		match stream {
			Ok(stream) => {
				println!("accepted new connection");

				thread::spawn(move || {
					if let Err(e) = handle_connection(stream) {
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

fn handle_connection(mut stream: TcpStream) -> io::Result<()> {
	let mut scoop = [0u8; 512];

	loop {
		let count = stream.read(&mut scoop)?;
		if count == 0 {
			println!("Client Disconnected");
			break Ok(());
		}
		stream.write_all(b"+PONG\r\n")?;
	}
}
