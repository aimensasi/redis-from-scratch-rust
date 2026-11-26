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
			Reply::Error(kind, r) => format!("-{:?} {}\r\n", kind, r).into_bytes(),
			Reply::Null => b"$-1\r\n".to_vec(),
		}
	}
}
