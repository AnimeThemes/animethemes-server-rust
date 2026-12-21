use std::sync::OnceLock;

use hash_ids::HashIds;
use laravel::model::{Model, UpdateBuilder};
use laravel_sortable::Sortable;

use crate::config::hashids::HashidsConfig;

pub mod admin;
pub mod auth;
pub mod content;
pub mod document;
pub mod list;
pub mod user;

pub trait Nameable {
    fn label(&self) -> &'static str;

    fn get_name(&mut self) -> impl Future<Output = laravel::Result<String>> + Send;
}

pub trait HasHashId {
    fn hashids(&self) -> Vec<u64>;

    fn encode_hashid(&self) -> String {
        static HASHIDS: OnceLock<HashIds> = OnceLock::new();

        let hashids = HASHIDS.get_or_init(|| {
            let config = laravel::config();
            let config = config.section::<HashidsConfig>();

            HashIds::builder().with_salt(config.salt.as_str()).finish()
        });

        hashids.encode(&self.hashids())
    }

    fn update_hashid(&self) -> impl Future<Output = laravel::Result<()>> + Send;
}

pub trait SortableExt: Sortable {
    fn move_to(mut self, position: i64) -> impl Future<Output = laravel::Result<Self>> + Send
    where
        <<Self as Model>::MassUpdate as IntoFuture>::IntoFuture: Send,
    {
        async move {
            let column = Self::order_column();
            let current = *column.get(&self);

            if position == current {
                return Ok(self);
            }

            let max = self.highest_order_number().await?;

            if position < 1 || position > max {
                return Err(laravel::Error::msg(format!("Invalid position: {position}")));
            }

            if position < current {
                self.sort_query()
                    .filter(column.ge(position))
                    .filter(column.lt(current))
                    .increment(column, 1_i64)
                    .await?;
            } else {
                self.sort_query()
                    .filter(column.gt(current))
                    .filter(column.le(position))
                    .decrement(column, 1_i64)
                    .await?;
            }

            UpdateBuilder::new(&mut self).set(column, position).await?;

            Ok(self)
        }
    }
}

impl<T: Sortable> SortableExt for T {}
