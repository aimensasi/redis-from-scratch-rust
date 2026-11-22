use codecrafters_redis::parser::{ParseError, parse_array};

fn complete_array(input: &[u8], expected_items: &[&str], expected_position: usize) {
	let (items, next_position) = parse_array(input, 1).unwrap();
	assert_eq!(items, expected_items);
	assert_eq!(next_position, expected_position);
}

fn incomplete_array(input: &[u8]) {
	let result = parse_array(input, 1);
	assert_eq!(
		result,
		Err(ParseError::InComplete),
		"input was {:?}",
		String::from_utf8_lossy(input)
	);
}

fn invalid_array(input: &[u8]) {
	let result = parse_array(input, 1);
	assert!(
		matches!(result, Err(ParseError::Invalid(_))),
		"expected Invalid, got {:?} for input {:?}",
		result,
		String::from_utf8_lossy(input)
	);
}

// Complete

#[test]
fn single_element() {
	complete_array(b"*1\r\n$4\r\nPING\r\n", &["PING"], 14);
}

#[test]
fn two_elements() {
	complete_array(b"*2\r\n$4\r\nECHO\r\n$3\r\nhey\r\n", &["ECHO", "hey"], 23);
}

#[test]
fn empty_array() {
	complete_array(b"*0\r\n", &[], 4);
}

#[test]
fn empty_element() {
	complete_array(b"*2\r\n$0\r\n\r\n$1\r\nx\r\n", &["", "x"], 17);
}

#[test]
fn element_containing_crlf() {
	complete_array(b"*1\r\n$4\r\na\r\nb\r\n", &["a\r\nb"], 14);
}

#[test]
fn stops_before_next_command() {
	complete_array(b"*1\r\n$4\r\nPING\r\n*1\r\n$4\r\nPING\r\n", &["PING"], 14);
}

// Incomplete

#[test]
fn only_type_byte() {
	incomplete_array(b"*");
}

#[test]
fn partial_count_line() {
	incomplete_array(b"*2\r");
}

#[test]
fn count_only() {
	incomplete_array(b"*2\r\n");
}

#[test]
fn first_element_partial() {
	incomplete_array(b"*2\r\n$4\r\nEC");
}

#[test]
fn second_element_missing() {
	incomplete_array(b"*2\r\n$4\r\nECHO\r\n");
}

#[test]
fn second_element_partial() {
	incomplete_array(b"*2\r\n$4\r\nECHO\r\n$3\r\nhe");
}

// Invalid

#[test]
fn count_not_a_number() {
	invalid_array(b"*x\r\n");
}

#[test]
fn negative_count() {
	invalid_array(b"*-1\r\n");
}

#[test]
fn element_not_bulk_string() {
	invalid_array(b"*1\r\n+PING\r\n");
}

#[test]
fn second_element_not_bulk_string() {
	invalid_array(b"*2\r\n$4\r\nECHO\r\n:5\r\n");
}

#[test]
fn nested_array() {
	invalid_array(b"*1\r\n*1\r\n$4\r\nPING\r\n");
}

#[test]
fn invalid_element() {
	invalid_array(b"*1\r\n$2\r\nhello\r\n");
}
