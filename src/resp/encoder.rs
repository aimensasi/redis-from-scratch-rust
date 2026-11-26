pub enum Reply {
	Simple(String),
	Error(String),
	Bulk(String),
	Null,
}

impl Reply {
	pub fn encode(&self) -> Vec<u8> {
		match self {
			Reply::Simple(r) => format!("+{}\r\n", r).into_bytes(),
			Reply::Bulk(r) => format!("${}\r\n{}\r\n", r.len(), r).into_bytes(),
			Reply::Error(r) => format!("-ERR {}\r\n", r).into_bytes(),
			Reply::Null => b"$-1\r\n".to_vec(),
		}
	}
}
