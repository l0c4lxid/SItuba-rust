//! Phone number handling for Supabase Auth.
//!
//! The old app stores local Indonesian numbers ("08xx", "0301"). Supabase Auth requires
//! E.164, so every sign-in normalizes first.
//!
//! The phone number is also the **auth identifier**: Supabase Auth is addressed with an
//! email derived from it (`628123456789@situba.invalid`), because the Phone provider would
//! otherwise need an SMS gateway just to allow a password sign-in. The user never sees the
//! derived address; they type their phone number. `.invalid` is a reserved TLD (RFC 2606)
//! so the address can never receive mail.

/// Normalize a phone number to E.164-ish form:
/// - `0812...`  -> `+62812...`
/// - `62812...` -> `+62812...`
/// - `812...`   -> `+62812...`
/// - `+62...`   -> unchanged
/// - anything already starting with `+` is kept as digits with the plus.
pub fn normalize_phone(raw: &str) -> String {
    let trimmed = raw.trim();
    let had_plus = trimmed.starts_with('+');
    let digits: String = trimmed.chars().filter(|c| c.is_ascii_digit()).collect();

    if had_plus {
        return format!("+{digits}");
    }
    if digits.is_empty() {
        return String::new();
    }
    if let Some(rest) = digits.strip_prefix("62") {
        return format!("+62{rest}");
    }
    if let Some(rest) = digits.strip_prefix('0') {
        return format!("+62{rest}");
    }
    if digits.starts_with('8') {
        return format!("+62{digits}");
    }
    format!("+{digits}")
}

/// Human-friendly local form for display: `+62812...` -> `0812...`.
pub fn display_phone(raw: &str) -> String {
    if let Some(rest) = raw.trim().strip_prefix("+62") {
        format!("0{rest}")
    } else {
        raw.trim().to_string()
    }
}

/// The Supabase Auth identifier derived from a phone number:
/// `08123456789` -> `628123456789@situba.invalid`.
///
/// Empty input yields an empty string so callers keep rejecting blank input first.
pub fn auth_email(phone: &str) -> String {
    let normalized = normalize_phone(phone);
    if normalized.is_empty() {
        return String::new();
    }
    format!("{}@situba.invalid", normalized.trim_start_matches('+'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_numbers() {
        assert_eq!(normalize_phone("08123456789"), "+628123456789");
        assert_eq!(normalize_phone("628123456789"), "+628123456789");
        assert_eq!(normalize_phone("8123456789"), "+628123456789");
        assert_eq!(normalize_phone("+62 812-3456-789"), "+628123456789");
        assert_eq!(normalize_phone("0301"), "+62301");
        assert_eq!(normalize_phone(""), "");
    }

    #[test]
    fn display_round_trip() {
        assert_eq!(display_phone("+628123456789"), "08123456789");
    }

    #[test]
    fn identifier_from_phone() {
        assert_eq!(auth_email("081200000004"), "6281200000004@situba.invalid");
        assert_eq!(auth_email("6281200000004"), "6281200000004@situba.invalid");
        assert_eq!(auth_email("+62 812-0000-0004"), "6281200000004@situba.invalid");
        assert_eq!(auth_email("  "), "");
    }
}
