use codecrafters_redis::resp::parser::{ParseError, parse_bulk_string};

fn complete_bulk_string(input: &[u8], expected_value: &str, expected_position: usize) {
	let (value, next_position) = parse_bulk_string(input, 1).unwrap();
	assert_eq!(next_position, expected_position);
	assert_eq!(value, expected_value);
}

fn incomplete_bulk_string(input: &[u8]) {
	let result = parse_bulk_string(input, 1);
	assert_eq!(
		result,
		Err(ParseError::InComplete),
		"input was {:?}",
		String::from_utf8_lossy(input)
	);
}

fn invalid_bulk_string(input: &[u8]) {
	let result = parse_bulk_string(input, 1);
	assert!(
		matches!(result, Err(ParseError::Invalid(_))),
		"expected Invalid, got {:?} for input {:?}",
		result,
		String::from_utf8_lossy(input)
	);
}

// Complete

#[test]
fn plain_value() {
	complete_bulk_string(b"$4\r\nPING\r\n", "PING", 10);
}

#[test]
fn empty_value() {
	complete_bulk_string(b"$0\r\n\r\n", "", 6);
}

#[test]
fn multi_digit_length() {
	complete_bulk_string(b"$10\r\nhelloworld\r\n", "helloworld", 17);
}

#[test]
fn stops_before_next_value() {
	complete_bulk_string(b"$4\r\nPING\r\n$3\r\nhey\r\n", "PING", 10);
}

#[test]
fn content_containing_crlf() {
	complete_bulk_string(b"$4\r\na\r\nb\r\n", "a\r\nb", 10);
}

// Incomplete

#[test]
fn only_type_byte() {
	incomplete_bulk_string(b"$");
}

#[test]
fn partial_length_line() {
	incomplete_bulk_string(b"$4\r");
}

#[test]
fn partial_content() {
	incomplete_bulk_string(b"$4\r\nPI");
}

#[test]
fn missing_closing_crlf() {
	incomplete_bulk_string(b"$4\r\nPING");
}

#[test]
fn partial_closing_crlf() {
	incomplete_bulk_string(b"$4\r\nPING\r");
}

// Invalid

#[test]
fn length_not_a_number() {
	invalid_bulk_string(b"$abc\r\nPING\r\n");
}

#[test]
fn negative_length() {
	invalid_bulk_string(b"$-1\r\n");
}

#[test]
fn content_longer_than_length() {
	invalid_bulk_string(b"$2\r\nhello\r\n");
}

#[test]
fn missing_crlf_after_content() {
	invalid_bulk_string(b"$4\r\nPINGxx");
}
