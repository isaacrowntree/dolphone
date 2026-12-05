//! The Messages PIN's one rule, which phoned enforces and every front end's keyboard
//! checks before sending.

/// A PIN: 4 to 12 digits.
pub fn valid(pin: &str) -> bool {
    (4..=12).contains(&pin.len()) && pin.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    #[test]
    fn four_to_twelve_digits() {
        assert!(super::valid("1234") && super::valid("123456789012"));
        assert!(!super::valid("123") && !super::valid("1234567890123") && !super::valid("12a4"));
    }
}
