use async_graphql::{EmptySubscription, Schema};
use laravel::console::{Console, command};

use crate::graphql::mutation::Mutation;
use crate::graphql::query::Query;

/// Print the schema in SDL format
#[command("print:schema")]
pub async fn print_schema(console: &mut Console) -> laravel::Result<()> {
    let schema = Schema::build(Query::default(), Mutation::default(), EmptySubscription).finish();

    console.info(schema.sdl());

    Ok(())
}
