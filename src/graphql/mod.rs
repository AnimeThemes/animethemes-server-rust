use async_graphql::Context;

pub mod cursor;
pub mod enums;
pub mod errors;
pub mod inputs;
pub mod loaders;
pub mod mutation;
pub mod mutations;
pub mod queries;
pub mod query;
pub mod types;
pub mod utils;

pub fn is_development(_ctx: &Context) -> bool {
    let environment = &laravel::config().app.env;

    environment.is_local()
}
