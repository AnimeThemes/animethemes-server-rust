use async_graphql::Result;
use laravel::time::Timestamp;
use laravel::time::fmt::strtime;
use laravel::validation::InvalidInput;

pub fn format_datetime(dt: &Timestamp, format: &str) -> Result<String> {
    strtime::format(format, *dt).map_err(|_| {
        let mut errors = InvalidInput::new();

        errors.add("format", format!("Invalid datetime format: {format}"));

        errors.into()
    })
}

pub fn format_option_datetime(dt: Option<&Timestamp>, format: &str) -> Result<Option<String>> {
    dt.map(|dt| format_datetime(dt, format)).transpose()
}
