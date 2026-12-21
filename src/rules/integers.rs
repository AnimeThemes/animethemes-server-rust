use laravel::validation::{Field, RuleError, ValidationRule};

/// Validates async_graphql::MaybeUndefined<i32>
pub struct Range<const MIN: i32, const MAX: i32>;

impl<const MIN: i32, const MAX: i32> ValidationRule for Range<MIN, MAX> {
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

        let valid = value
            .as_number()
            .and_then(|number| number.to_string().parse::<i32>().ok())
            .is_some_and(|number| (MIN..=MAX).contains(&number));

        if valid {
            return Ok(());
        }

        Err(field.reject(format!("The :attribute must be between {MIN} and {MAX}.")))
    }
}
