use std::ops::{Range, RangeInclusive};

/// Gets the time of day from an RFC 3339 timestamp.
///
/// Returns the time as `HH:MM:SS.mmm`. Does not change the UTC offset.
/// Returns `None` if the timestamp is not valid.
pub fn time_of_day(timestamp: &str) -> Option<String> {
    let bytes = timestamp.as_bytes();
    let separators_ok = bytes.len() >= 20
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && matches!(bytes[10], b'T' | b't' | b' ')
        && bytes[13] == b':'
        && bytes[16] == b':';
    if !separators_ok {
        return None;
    }

    let year = number(timestamp, 0..4, 0..=9999)?;
    let month = number(timestamp, 5..7, 1..=12)?;
    number(timestamp, 8..10, 1..=days_in_month(year, month))?;
    number(timestamp, 11..13, 0..=23)?;
    number(timestamp, 14..16, 0..=59)?;
    // The value 60 is a leap second.
    number(timestamp, 17..19, 0..=60)?;

    let mut offset = timestamp.get(19..)?;
    let mut fraction = "";
    if let Some(rest) = offset.strip_prefix('.') {
        let length = rest.bytes().take_while(u8::is_ascii_digit).count();
        if length == 0 {
            return None;
        }
        fraction = &rest[..length];
        offset = &rest[length..];
    }
    if !is_offset(offset) {
        return None;
    }

    Some(format!("{}.{:0<3.3}", &timestamp[11..19], fraction))
}

/// Reads the digits in `range`. Returns `None` if the number is not in `limits`.
fn number(text: &str, range: Range<usize>, limits: RangeInclusive<u32>) -> Option<u32> {
    let digits = text.get(range)?;
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok().filter(|n| limits.contains(n))
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Returns `true` if `text` is `Z` or a UTC offset such as `+02:00`.
fn is_offset(text: &str) -> bool {
    if text == "Z" || text == "z" {
        return true;
    }
    text.len() == 6
        && (text.starts_with('+') || text.starts_with('-'))
        && text.as_bytes()[3] == b':'
        && number(text, 1..3, 0..=23).is_some()
        && number(text, 4..6, 0..=59).is_some()
}

#[cfg(test)]
mod test {
    use super::time_of_day;

    #[test]
    fn reads_valid_timestamps() {
        for (input, expected) in [
            ("2020-02-03T12:34:56Z", "12:34:56.000"),
            ("2020-02-03t12:34:56z", "12:34:56.000"),
            ("2020-02-03 12:34:56.7Z", "12:34:56.700"),
            ("2020-02-29T12:34:56.123987+02:00", "12:34:56.123"),
            ("2000-02-29T23:59:60-11:30", "23:59:60.000"),
        ] {
            assert_eq!(time_of_day(input).as_deref(), Some(expected), "{}", input);
        }
    }

    #[test]
    fn rejects_timestamps_that_are_not_valid() {
        for input in [
            "",
            "nope",
            "2020-02-03",
            "2020-02-03T12:34:56",
            "2020-02-03T12:34:56.Z",
            "2020-02-03T12:34:56+0200",
            "2020-02-03T12:34:56+24:00",
            "2020-02-03T12:34:56Zjunk",
            "2020-02-03T24:00:00Z",
            "2020-02-03T12:60:00Z",
            "2020-13-03T12:34:56Z",
            "2021-02-29T12:34:56Z",
            "1900-02-29T12:34:56Z",
            "2020-04-31T12:34:56Z",
            "+020-02-03T12:34:56Z",
            "2020-02-03T12:34:5\u{e9}Z",
            "\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}\u{20ac}",
        ] {
            assert_eq!(time_of_day(input), None, "{}", input);
        }
    }
}
