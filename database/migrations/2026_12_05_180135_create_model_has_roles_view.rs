use laravel::db::Connection;

pub async fn migrate(connection: &Connection) -> laravel::Result<()> {
    connection
        .query(
            r#"
            CREATE OR REPLACE VIEW model_has_roles AS
            SELECT
                user_id AS model_id,
                'App\\Models\\Auth\\User' AS model_type,
                role_id
            FROM user_roles
            "#,
        )
        .statement()
        .await?;

    Ok(())
}
