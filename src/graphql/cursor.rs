use async_graphql::connection::{
    Connection, DefaultConnectionName, Edge, EdgeNameType, EmptyFields, OpaqueCursor, query,
};
use async_graphql::{Context, Error, OutputType, Result};
use laravel::db::{self, AssertSqlSafe, Builder, Condition, Direction, Driver, Expr, Value};
use laravel::model::Model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::graphql::inputs::pagination_input::PaginationInput;

const DEFAULT_PAGE_SIZE: usize = 15;

#[derive(Debug, Clone)]
pub enum CursorSortKey<C = &'static str> {
    Column(C),
    Random { id: C },
}

#[derive(Debug, Clone)]
pub struct CursorSort<C = &'static str> {
    pub key: CursorSortKey<C>,
    pub order: Direction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CursorValue {
    Boolean(bool),
    SmallInteger(i16),
    Integer(i32),
    BigInteger(i64),
    UnsignedInteger(u64),
    Real(f32),
    Double(f64),
    Text(String),
    Timestamp(Timestamp),
}

impl TryFrom<Value<'_>> for CursorValue {
    type Error = Error;

    fn try_from(value: Value<'_>) -> Result<Self> {
        Ok(match value {
            Value::Boolean(Some(v)) => Self::Boolean(v),
            Value::SmallInteger(Some(v)) => Self::SmallInteger(v),
            Value::Integer(Some(v)) => Self::Integer(v),
            Value::BigInteger(Some(v)) => Self::BigInteger(v),
            Value::UnsignedInteger(Some(v)) => Self::UnsignedInteger(v),
            Value::Real(Some(v)) => Self::Real(v),
            Value::Double(Some(v)) => Self::Double(v),
            Value::Text(Some(v)) => Self::Text(v.into_owned()),
            Value::Timestamp(Some(v)) => Self::Timestamp(v),

            _ => {
                return Err(Error::new("Unsupported or null cursor value"));
            }
        })
    }
}

impl CursorValue {
    fn as_db_value(&self) -> Value<'_> {
        match self {
            Self::Boolean(v) => (*v).into(),
            Self::SmallInteger(v) => (*v).into(),
            Self::Integer(v) => (*v).into(),
            Self::BigInteger(v) => (*v).into(),
            Self::UnsignedInteger(v) => (*v).into(),
            Self::Real(v) => (*v).into(),
            Self::Double(v) => (*v).into(),
            Self::Text(v) => v.as_str().into(),
            Self::Timestamp(v) => (*v).into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationCursor {
    pub values: Vec<CursorValue>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
}

fn quote_identifier(identifier: &str, driver: Driver) -> String {
    match driver {
        Driver::MySql | Driver::MariaDb => {
            format!("`{}`", identifier.replace('`', "``"))
        }

        _ => {
            format!("\"{}\"", identifier.replace('"', "\"\""))
        }
    }
}

fn qualified_column<M: Model>(column: &str, driver: Driver) -> String {
    let table = M::META
        .table
        .split('.')
        .map(|part| quote_identifier(part, driver))
        .collect::<Vec<_>>()
        .join(".");

    format!("{table}.{}", quote_identifier(column, driver))
}

fn random_expr<M: Model>(column: &str, seed: u64, driver: Driver) -> Expr {
    let column = qualified_column::<M>(column, driver);

    db::raw!(AssertSqlSafe(format!("MD5(CONCAT({column}, ':', '{seed}'))"))).into()
}

impl CursorSort {
    fn expression<M: Model>(&self, seed: u64, driver: Driver) -> Expr {
        match &self.key {
            CursorSortKey::Column(column) => db::col(format!("{}.{}", M::META.table, column)),

            CursorSortKey::Random { id } => random_expr::<M>(id, seed, driver),
        }
    }

    fn cursor_expression(&self, value: &CursorValue, seed: u64) -> Expr {
        let value = value.as_db_value();

        match &self.key {
            CursorSortKey::Column(_) => db::expr(value),

            CursorSortKey::Random { .. } => {
                let seed = seed.to_string();

                db::raw!(
                    "md5(concat(
                        CAST({value} AS text),
                        ':',
                        CAST({seed} AS text)
                    ))"
                )
                .into()
            }
        }
    }

    fn source_column(&self) -> &'static str {
        match &self.key {
            CursorSortKey::Column(column) => *column,
            CursorSortKey::Random { id } => *id,
        }
    }
}

fn model_value<M: Model>(model: &M, column: &str) -> Result<CursorValue> {
    let field = M::META
        .columns
        .iter()
        .find(|field| field.name == column)
        .ok_or_else(|| Error::new(format!("Unknown cursor column: {column}")))?;

    CursorValue::try_from((field.value)(model))
}

fn build_condition<M: Model>(
    sorts: &[CursorSort],
    values: &[CursorValue],
    seed: u64,
    is_after: bool,
    driver: Driver,
) -> Result<Condition> {
    if values.len() != sorts.len() {
        return Err(Error::new("Invalid pagination cursor"));
    }

    let mut condition = db::any(Vec::<Condition>::new());

    for i in 0..sorts.len() {
        let mut branch = db::all(Vec::<Condition>::new());

        for j in 0..i {
            let left = sorts[j].expression::<M>(seed, driver);

            let right = sorts[j].cursor_expression(&values[j], seed);

            branch &= left.eq(right);
        }

        let left = sorts[i].expression::<M>(seed, driver);

        let right = sorts[i].cursor_expression(&values[i], seed);

        let comparison = match (&sorts[i].order, is_after) {
            (Direction::Asc, true) => left.gt(right),
            (Direction::Desc, true) => left.lt(right),
            (Direction::Asc, false) => left.lt(right),
            (Direction::Desc, false) => left.gt(right),
        };

        branch &= comparison;
        condition |= branch;
    }

    Ok(condition)
}

pub async fn cursor_paginate<M, Node, EdgeName>(
    builder: Builder<M>,
    _ctx: &Context<'_>,
    mut sorts: Vec<CursorSort>,
    pagination: Option<PaginationInput>,
) -> Result<Connection<OpaqueCursor<PaginationCursor>, Node, EmptyFields, EmptyFields, DefaultConnectionName, EdgeName>>
where
    M: Model,
    Node: OutputType + From<M>,
    EdgeName: EdgeNameType,
{
    let pagination = pagination.unwrap_or_default();

    if sorts.is_empty() {
        return Err(Error::new("At least one cursor sort is required"));
    }

    for sort in &sorts {
        let column = sort.source_column();

        if !M::META.columns.iter().any(|f| f.name == column) {
            return Err(Error::new(format!("Unknown cursor column: {column}")));
        }
    }

    let key = M::META.key.name();

    if !sorts.iter().any(|sort| {
        matches!(
            &sort.key,
            CursorSortKey::Column(column) if *column == key
        )
    }) {
        sorts.push(CursorSort {
            key: CursorSortKey::Column(key),
            order: Direction::Asc,
        });
    }

    query(
        pagination.after,
        pagination.before,
        pagination.first,
        pagination.last,
        move |after: Option<OpaqueCursor<PaginationCursor>>,
              before: Option<OpaqueCursor<PaginationCursor>>,
              first: Option<usize>,
              last: Option<usize>| async move {
            let has_after = after.is_some();
            let has_before = before.is_some();
            let is_backward = last.is_some();

            let limit = first.or(last).unwrap_or(DEFAULT_PAGE_SIZE);

            let has_random_sort = sorts
                .iter()
                .any(|sort| matches!(&sort.key, CursorSortKey::Random { .. }));

            let after_seed = after.as_ref().and_then(|OpaqueCursor(cursor)| cursor.seed);

            let before_seed = before.as_ref().and_then(|OpaqueCursor(cursor)| cursor.seed);

            if has_random_sort {
                if (has_after && after_seed.is_none()) || (has_before && before_seed.is_none()) {
                    return Err(Error::new("Random pagination requires a cursor seed"));
                }

                if let (Some(a), Some(b)) = (after_seed, before_seed) {
                    if a != b {
                        return Err(Error::new("Pagination cursors have different seeds"));
                    }
                }
            }

            let seed = if has_random_sort {
                after_seed.or(before_seed).unwrap_or_else(rand::random::<u64>)
            } else {
                0
            };

            let cursor_seed = has_random_sort.then_some(seed);

            let driver = match M::META.connection {
                Some(name) => db::connection(name),
                None => db::default_connection(),
            }
            .map_err(|err| Error::new(err.to_string()))?
            .driver();

            let mut builder = builder.unordered();

            if let Some(OpaqueCursor(after)) = after {
                builder = builder.filter(build_condition::<M>(&sorts, &after.values, seed, true, driver)?);
            }

            if let Some(OpaqueCursor(before)) = before {
                builder = builder.filter(build_condition::<M>(&sorts, &before.values, seed, false, driver)?);
            }

            for sort in &sorts {
                let direction = match (&sort.order, is_backward) {
                    (Direction::Asc, false) => Direction::Asc,
                    (Direction::Desc, false) => Direction::Desc,
                    (Direction::Asc, true) => Direction::Desc,
                    (Direction::Desc, true) => Direction::Asc,
                };

                builder = builder.order_by(sort.expression::<M>(seed, driver).order(direction));
            }

            let mut models: Vec<M> = builder
                .limit(limit as u64 + 1)
                .get()
                .await
                .map_err(|error| Error::new(error.to_string()))?;

            let has_extra_item = models.len() > limit;

            if has_extra_item {
                models.pop();
            }

            if is_backward {
                models.reverse();
            }

            let has_previous_page = if is_backward { has_extra_item } else { has_after };

            let has_next_page = if is_backward { has_before } else { has_extra_item };

            let mut connection = Connection::new(has_previous_page, has_next_page);

            for model in models {
                let values = sorts
                    .iter()
                    .map(|sort| model_value(&model, sort.source_column()))
                    .collect::<Result<Vec<_>>>()?;

                connection.edges.push(Edge::new(
                    OpaqueCursor(PaginationCursor {
                        values,
                        seed: cursor_seed,
                    }),
                    Node::from(model),
                ));
            }

            Ok::<_, Error>(connection)
        },
    )
    .await
}
