use serde::{Deserialize, Serialize};
use std::fmt;

/// Bilingual string (Persian + English). Every user-facing message is produced
/// in both languages so the WebView can switch FA/EN instantly.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct I18n {
    pub fa: String,
    pub en: String,
}

impl I18n {
    pub fn new(fa: impl Into<String>, en: impl Into<String>) -> Self {
        Self {
            fa: fa.into(),
            en: en.into(),
        }
    }
}

/// Error returned to the WebView. It serializes as `{ fa, en }` so the
/// frontend can show a localized message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppError {
    pub fa: String,
    pub en: String,
}

impl AppError {
    pub fn new(fa: impl Into<String>, en: impl Into<String>) -> Self {
        Self {
            fa: fa.into(),
            en: en.into(),
        }
    }

    pub fn from_i18n(v: I18n) -> Self {
        Self {
            fa: v.fa,
            en: v.en,
        }
    }

    pub fn to_i18n(&self) -> I18n {
        I18n::new(self.fa.clone(), self.en.clone())
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.en, self.fa)
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        Self::new(format!("خطای سیستم: {e}"), format!("System error: {e}"))
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        Self::new(
            format!("خطا در خواندن/نوشتن داده: {e}"),
            format!("Data serialization error: {e}"),
        )
    }
}
