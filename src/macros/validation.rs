#[macro_export]
macro_rules! impl_enum_project {
    ($enum:ty, $($variant:ident),+ $(,)?) => {
        impl laravel::validation::__private::Project for $enum {
            const HAS_TRANSFORM: bool = false;

            fn project<'a>(
                &'a self,
                raw: Option<&'a laravel::validation::InputValue>,
                ctx: &laravel::validation::__private::ProjectContext,
            ) -> laravel::validation::__private::Decoded<'a> {
                let value: &'static i32 = match self {
                    $(
                        Self::$variant => &(Self::$variant as i32),
                    )+
                };

                laravel::validation::__private::Project::project(
                    value, raw, ctx,
                )
            }

            fn transform(&mut self) {}
        }
    };
}
