use laravel::validation::{Field, RuleError, ValidationRule};

fn require_char(field: &Field<'_>, predicate: impl Fn(char) -> bool, message: &'static str) -> Result<(), RuleError> {
    match field.value.and_then(|value| value.as_str()) {
        Some(value) if value.chars().any(predicate) => Ok(()),
        _ => Err(field.reject(message)),
    }
}

macro_rules! char_rule {
    ($name:ident, $predicate:expr, $message:literal) => {
        pub struct $name;

        impl ValidationRule for $name {
            fn implicit(&self) -> bool {
                true
            }

            async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
                require_char(field, $predicate, $message)
            }
        }
    };
}

char_rule!(
    HasUppercase,
    char::is_uppercase,
    "The :attribute must contain at least one uppercase letter."
);

char_rule!(
    HasLowercase,
    char::is_lowercase,
    "The :attribute must contain at least one lowercase letter."
);

char_rule!(
    HasNumber,
    char::is_numeric,
    "The :attribute must contain at least one number."
);

char_rule!(
    HasSymbol,
    |c: char| c.is_ascii_punctuation(),
    "The :attribute must contain at least one symbol."
);
