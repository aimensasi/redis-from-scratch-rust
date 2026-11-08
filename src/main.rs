use std::io::Read;
use std::io::Write;
use std::net::TcpListener;

fn main() {
	// You can use print statements as follows for debugging, they'll be visible when running tests.
	println!("Logs from your program will appear here!");

	// Uncomment the code below to pass the first stage
	//
	let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

	for stream in listener.incoming() {
		match stream {
			Ok(mut stream) => {
				println!("accepted new connection");
				let mut scoop = [0u8; 512];

				loop {
					match stream.read(&mut scoop) {
						Ok(0) => {
							println!("Client Disconnected");
							break;
						}
						Ok(_) => match stream.write_all(b"+PONG\r\n") {
							Ok(_) => {
								println!("Wrote line ");
							}
							Err(e) => {
								println!("Something broke while writing {}", e);
								break;
							}
						},
						Err(e) => {
							println!("Error reading commands {}", e);
							break;
						}
					}
				}
			}
			Err(e) => {
				println!("error: {}", e);
			}
		}
	}
}
