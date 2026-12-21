use laravel::validation::{Field, RuleError, ValidationRule};

/// Validates async_graphql::MaybeUndefined<String>
pub struct Length<const MIN: usize, const MAX: usize>;

impl<const MIN: usize, const MAX: usize> ValidationRule for Length<MIN, MAX> {
    fn implicit(&self) -> bool {
        true
    }

    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value else {
            return Ok(());
        };

        if value.is_null() {
            return Ok(());
        }

        if value
            .as_str()
            .is_some_and(|text| (MIN..=MAX).contains(&text.chars().count()))
        {
            return Ok(());
        }

        Err(field.reject(format!("The :attribute must be between {MIN} and {MAX} characters.")))
    }
}
