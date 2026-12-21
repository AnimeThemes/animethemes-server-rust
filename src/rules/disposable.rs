use laravel::validation::{Field, RuleError, ValidationRule};

pub struct NotDisposableEmail;

impl ValidationRule for NotDisposableEmail {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        if let Some(email) = field.value.and_then(|v| v.as_str())
            && disposable::is_email(email)
        {
            return Err(field.reject("Disposable email addresses are not allowed."));
        }

        Ok(())
    }
}
