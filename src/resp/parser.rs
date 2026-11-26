use std::str::FromStr;

#[derive(Debug, PartialEq)]
pub struct Parsed<'a> {
	pub args: Vec<&'a str>,
	pub used: usize,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
	InComplete,
	Invalid(String),
}

pub fn parse_command(bag: &[u8]) -> Result<Parsed<'_>, ParseError> {
	let Some(&first_item) = bag.get(0) else {
		return Err(ParseError::InComplete);
	};

	if first_item != b'*' {
		return Err(ParseError::Invalid(format!(
			"Expected *, got {:?}",
			first_item
		)));
	}

	return parse_array(bag, 1);
}

// 2\r\n$4\r\nECHO\r\n$3\r\nhey\r\n
pub fn parse_array(bag: &[u8], position: usize) -> Result<Parsed<'_>, ParseError> {
	let (length, content_start) = parse_number::<usize>(bag, position)?;
	let mut items: Vec<&str> = Vec::new();

	let mut start = content_start;
	for _ in 0..length {
		let Some(&ch) = bag.get(start) else {
			return Err(ParseError::InComplete);
		};

		if ch != b'$' {
			return Err(ParseError::Invalid(format!(
				"-ERR Protocol error: expected '$', got {:?}",
				ch as char
			)));
		}

		let (value, next_content) = parse_bulk_string(bag, start + 1)?;
		start = next_content;
		items.push(value);
	}

	println!("Result {:?}", items);
	return Ok(Parsed {
		args: items,
		used: start,
	});
}

pub fn parse_bulk_string(bag: &[u8], position: usize) -> Result<(&str, usize), ParseError> {
	let (length, content_start) = parse_number::<usize>(bag, position)?;
	let content_end = content_start + length;

	let Some(val) = bag.get(content_start..content_end) else {
		return Err(ParseError::InComplete);
	};

	let Ok(value) = str::from_utf8(val) else {
		return Err(ParseError::Invalid("Invalid string".into()));
	};

	let next = expect_crlf(bag, content_end)?;

	return Ok((value, next));
}

fn expect_crlf(bag: &[u8], position: usize) -> Result<usize, ParseError> {
	let next_position = position + 2;

	let Some(terminator) = bag.get(position..next_position) else {
		return Err(ParseError::InComplete);
	};

	if terminator != b"\r\n" {
		return Err(ParseError::Invalid("Invalid content length ".into()));
	}

	return Ok(next_position);
}

fn next_cr(bag: &[u8], position: usize) -> Option<usize> {
	let found_position = bag[position..]
		.windows(2)
		.position(|pair| pair == b"\r\n")?;

	return Some(found_position + position);
}

fn parse_number<T: FromStr>(bag: &[u8], position: usize) -> Result<(T, usize), ParseError> {
	let (value, next_position) = read_value(bag, position)?;

	let Ok(val_int) = value.parse::<T>() else {
		return Err(ParseError::Invalid(format!(
			"Unable to parse number {}",
			value
		)));
	};

	return Ok((val_int, next_position));
}

fn read_value(bag: &[u8], position: usize) -> Result<(&str, usize), ParseError> {
	let Some(next_position) = next_cr(bag, position) else {
		return Err(ParseError::InComplete);
	};

	let val = &bag[position..next_position];

	let Ok(val_str) = str::from_utf8(val) else {
		return Err(ParseError::Invalid("Invalid string".into()));
	};

	return Ok((val_str, next_position + 2));
}
