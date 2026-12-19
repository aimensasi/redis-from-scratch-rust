use std::{collections::BTreeMap, fmt::Display, str::FromStr, time::SystemTime};

pub type StreamField = Vec<(String, String)>;
pub type Stream = BTreeMap<StreamId, StreamField>;

#[derive(PartialEq, PartialOrd, Eq, Ord, Clone, Copy)]
pub struct StreamId {
	timestamp: u64,
	pub seq: u64,
}

pub enum InvalidStreamIdErr {
	NotIncreasing,
	Zero,
}

impl StreamId {
	pub fn new(t: u64, s: u64) -> Self {
		StreamId {
			timestamp: t,
			seq: s,
		}
	}

	pub fn validate(&self, prev: Option<&Self>) -> Result<(), InvalidStreamIdErr> {
		if self.timestamp == 0 && self.seq == 0 {
			return Err(InvalidStreamIdErr::Zero);
		};

		match prev {
			Some(id) if self <= id => Err(InvalidStreamIdErr::NotIncreasing),
			_ => Ok(()),
		}
	}
}

impl Display for StreamId {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}-{}", self.timestamp, self.seq)
	}
}

pub enum StreamIdSpec {
	Exact(StreamId),
	AutoSeq(u64),
	Auto,
}

impl StreamIdSpec {
	pub fn resolve(self, prev_id: Option<&StreamId>) -> StreamId {
		match self {
			StreamIdSpec::Exact(s) => s,
			StreamIdSpec::AutoSeq(t) => Self::generate_id(t, prev_id),
			StreamIdSpec::Auto => Self::generate_id(Self::generate_timestamp(), prev_id),
		}
	}

	fn generate_id(t: u64, prev_id: Option<&StreamId>) -> StreamId {
		StreamId {
			timestamp: t,
			seq: Self::generate_seq(t, prev_id),
		}
	}

	fn generate_timestamp() -> u64 {
		SystemTime::now()
			.duration_since(SystemTime::UNIX_EPOCH)
			.unwrap()
			.as_millis() as u64
	}

	fn generate_seq(current_timestamp: u64, prev_id: Option<&StreamId>) -> u64 {
		match prev_id {
			Some(id) if id.timestamp == current_timestamp => id.seq + 1,
			Some(_) => 0,
			None => u64::from(current_timestamp == 0),
		}
	}
}

#[derive(Debug)]
pub enum ParseStreamIdSpecErr {
	Invalid,
}

impl FromStr for StreamIdSpec {
	type Err = ParseStreamIdSpecErr;
	fn from_str(id: &str) -> Result<Self, Self::Err> {
		if matches!(id, "*") {
			return Ok(StreamIdSpec::Auto);
		}

		let Some((timestamp, seq)) = id.split_once('-') else {
			return Err(ParseStreamIdSpecErr::Invalid);
		};
		let timestamp = to_u64(timestamp)?;

		match seq {
			"*" => Ok(StreamIdSpec::AutoSeq(timestamp)),
			s => Ok(StreamIdSpec::Exact(StreamId {
				timestamp,
				seq: to_u64(s)?,
			})),
		}
	}
}

pub enum StreamQueryIdSpec {
	Exact(StreamId),
	AutoSeq(u64),
	Max,
	FromStart,
	TillEnd,
}

impl FromStr for StreamQueryIdSpec {
	type Err = ParseStreamIdSpecErr;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		if matches!(s, "$") {
			return Ok(StreamQueryIdSpec::Max);
		};

		if matches!(s, "-") {
			return Ok(StreamQueryIdSpec::FromStart);
		};

		if matches!(s, "+") {
			return Ok(StreamQueryIdSpec::TillEnd);
		};

		let chunks = s.split_once("-");

		let Some((t, s)) = chunks else {
			return match to_u64(s) {
				Ok(val) => Ok(StreamQueryIdSpec::AutoSeq(val)),
				Err(e) => Err(e),
			};
		};

		let (Ok(t), Ok(s)) = (to_u64(t), to_u64(s)) else {
			return Err(ParseStreamIdSpecErr::Invalid);
		};

		Ok(StreamQueryIdSpec::Exact(StreamId::new(t, s)))
	}
}

fn to_u64(s: &str) -> Result<u64, ParseStreamIdSpecErr> {
	s.parse::<u64>().map_err(|_| ParseStreamIdSpecErr::Invalid)
}
