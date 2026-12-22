//! The crate the shared rust workflows run on in this repo's ci.

/// Formats a number in base ten.
///
/// ```
/// assert_eq!(fixture::decimal(42), "42");
/// ```
pub fn decimal(n: u64) -> String {
    itoa::Buffer::new().format(n).to_owned()
}

#[cfg(test)]
mod tests {
    use super::decimal;

    #[test]
    fn formats_the_largest_number() {
        assert_eq!(decimal(u64::MAX), "18446744073709551615");
    }
}
