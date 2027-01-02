// Small input validation helpers shared by the handlers

use crate::error::{AppError, AppResult};

/// Rejects any value that is not in the allowed list.
pub fn one_of(value: &str, allowed: &[&str], field: &str) -> AppResult<()> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(AppError::BadRequest(format!(
            "{field} must be one of: {}",
            allowed.join(", ")
        )))
    }
}

/// Rejects blank text and returns the trimmed value.
pub fn require<'a>(value: &'a str, field: &str) -> AppResult<&'a str> {
    let value = value.trim();
    if value.is_empty() {
        Err(AppError::BadRequest(format!("{field} is required!")))
    } else {
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // blank text should be rejected
    fn blank_text_rejected() {
        assert!(require(" ", "Name").is_err());
        assert!(require("Sarah", "Name").is_ok());
    }

    #[test]
    // only listed values should pass
    fn only_listed_values_pass() {
        assert!(one_of("Sarah", &["Sarah", "John"], "Name").is_ok());
        assert!(one_of("Mary", &["Sarah", "John"], "Name").is_err());
    }

    #[test]
    fn case_must_match_exactly() {
        assert!(one_of("won", &["Won"], "Stage").is_err());
    }
}
