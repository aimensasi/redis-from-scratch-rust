use std::{
	collections::{BTreeMap, HashMap},
	fmt::Display,
	str::FromStr,
	time::SystemTime,
};

pub type StreamField = HashMap<String, String>;
pub type Stream = BTreeMap<StreamId, StreamField>;

#[derive(PartialEq, PartialOrd, Eq, Ord, Clone, Copy)]
pub struct StreamId {
	timestamp: u64,
	seq: u64,
}

pub enum InvalidStreamIdErr {
	NotIncreasing,
	Zero,
}

impl StreamId {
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

pub enum ParseStreamIdSpecErr {
	Invalid,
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

impl FromStr for StreamIdSpec {
	type Err = ParseStreamIdSpecErr;
	fn from_str(id: &str) -> Result<Self, Self::Err> {
		if matches!(id, "*") {
			return Ok(StreamIdSpec::Auto);
		}

		let to_u64 = |val: &str| {
			val
				.parse::<u64>()
				.map_err(|_| ParseStreamIdSpecErr::Invalid)
		};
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
