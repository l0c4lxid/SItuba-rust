//! The Rust port of `app/Text/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// One PCRE whitespace byte: `\s` without `/u` matches HT, LF, VT, FF, CR and space.
fn is_whitespace(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// Port of `compress_whitespace` (`app/Text/Whitespace.php:8`).
///
/// `preg_replace('/\s+/', ' ', $text)` without `/u` works on bytes, so non-ASCII bytes are
/// left untouched and each run of ASCII whitespace becomes a single space. Leading and
/// trailing runs therefore stay as one space.
pub fn compress_whitespace(text: String) -> Result<String, String> {
    let mut out = Vec::with_capacity(text.len());
    let mut in_run = false;
    for &b in text.as_bytes() {
        if is_whitespace(b) {
            if !in_run {
                out.push(b' ');
                in_run = true;
            }
        } else {
            out.push(b);
            in_run = false;
        }
    }
    String::from_utf8(out).map_err(|e| format!("invalid UTF-8: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compress(text: &str) -> String {
        compress_whitespace(text.to_string()).unwrap()
    }

    #[test]
    fn collapses_each_whitespace_run() {
        assert_eq!(compress("a  b\t\tc\n\nd"), "a b c d");
    }

    #[test]
    fn keeps_one_space_at_the_edges() {
        assert_eq!(compress("  a  "), " a ");
        assert_eq!(compress("\n\t"), " ");
    }

    #[test]
    fn covers_every_ascii_whitespace_byte() {
        assert_eq!(compress("a \t\n\x0b\x0c\r b"), "a b");
    }

    #[test]
    fn leaves_non_ascii_bytes_alone() {
        assert_eq!(compress("TBC\u{a0}warga"), "TBC\u{a0}warga");
        assert_eq!(
            compress("Surakarta \u{2014} Solo"),
            "Surakarta \u{2014} Solo"
        );
    }

    #[test]
    fn keeps_a_plain_string_as_is() {
        assert_eq!(compress("no whitespace here"), "no whitespace here");
        assert_eq!(compress(""), "");
    }
}
