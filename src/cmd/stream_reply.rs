use crate::{
	resp::encoder::Reply,
	stream::{StreamField, StreamId},
};

pub(super) fn stream_reply((id, payload): (&StreamId, &StreamField)) -> Reply {
	let pairs = payload
		.iter()
		.flat_map(|(key, val)| [Reply::Bulk(key.clone()), Reply::Bulk(val.clone())])
		.collect();

	Reply::Array(vec![Reply::Bulk(id.to_string()), Reply::Array(pairs)])
}
