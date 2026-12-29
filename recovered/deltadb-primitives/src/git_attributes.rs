//! `deltadb::git_attributes::parse_config_bool` at `0x105e50b04`.

/// Decode a Git attribute boolean value. `None` represents a present bare
/// attribute; `Some(&[])` represents an explicitly empty value.
///
/// The binary returns a three-state byte: `0` false, `1` true, `2` invalid.
/// This translation maps the invalid state to `None`.
pub fn parse_config_bool(value: Option<&[u8]>) -> Option<bool> {
    let Some(value) = value else {
        return Some(true);
    };
    if value.is_empty() {
        return Some(false);
    }

    if value.eq_ignore_ascii_case(b"true")
        || value.eq_ignore_ascii_case(b"yes")
        || value.eq_ignore_ascii_case(b"on")
    {
        return Some(true);
    }
    if value.eq_ignore_ascii_case(b"false")
        || value.eq_ignore_ascii_case(b"no")
        || value.eq_ignore_ascii_case(b"off")
    {
        return Some(false);
    }

    let text = std::str::from_utf8(value).ok()?.trim();
    text.parse::<i64>().ok().map(|number| number != 0)
}

#[cfg(test)]
mod tests {
    use super::parse_config_bool;

    #[test]
    fn git_attribute_value_boundaries() {
        let cases: &[(Option<&[u8]>, Option<bool>)] = &[
            (None, Some(true)),
            (Some(b""), Some(false)),
            (Some(b"On"), Some(true)),
            (Some(b"nO"), Some(false)),
            (Some(b"yeS"), Some(true)),
            (Some(b"OFF"), Some(false)),
            (Some(b" TRUE "), None),
            (Some(b" -42 "), Some(true)),
            (Some(b" +0 "), Some(false)),
            (Some(b"-"), None),
            (Some(b"9223372036854775808"), None),
            (Some(&[0xff]), None),
        ];
        for &(value, expected) in cases {
            assert_eq!(parse_config_bool(value), expected, "{value:?}");
        }
    }
}
