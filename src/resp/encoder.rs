use std::fmt;

#[derive(Debug)]
pub enum ErrKind {
	Err,
	WrongType,
}

pub enum Reply {
	Simple(String),
	Error(ErrKind, String),
	Int(usize),
	Bulk(String),
	Array(Vec<Reply>),
	NullArray,
	Null,
}

impl Reply {
	pub fn err(message: impl Into<String>) -> Reply {
		Reply::Error(ErrKind::Err, message.into())
	}

	pub fn encode(&self) -> Vec<u8> {
		match self {
			Reply::Simple(r) => format!("+{}\r\n", r).into_bytes(),
			Reply::Int(r) => format!(":{}\r\n", r).into_bytes(),
			Reply::Bulk(r) => format!("${}\r\n{}\r\n", r.len(), r).into_bytes(),
			Reply::Error(kind, r) => format!("-{} {}\r\n", kind, r).into_bytes(),
			Reply::Array(list) => self.encode_array(list),
			Reply::NullArray => b"*-1\r\n".to_vec(),
			Reply::Null => b"$-1\r\n".to_vec(),
		}
	}

	fn encode_array(&self, list: &Vec<Reply>) -> Vec<u8> {
		let mut result: Vec<u8> = Vec::from(format!("*{}\r\n", list.len()));

		for item in list {
			result.extend(item.encode())
		}

		result
	}
}

impl fmt::Display for ErrKind {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		match self {
			ErrKind::Err => f.write_str("ERR"),
			ErrKind::WrongType => f.write_str("WRONGTYPE"),
		}
	}
}
