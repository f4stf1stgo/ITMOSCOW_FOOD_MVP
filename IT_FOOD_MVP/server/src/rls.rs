use shared::dto::Claims;
use sqlx::{Postgres, Transaction};

pub async fn begin_tenant<'a>(
    pool: &sqlx::PgPool,
    claims: &Claims,
) -> sqlx::Result<Transaction<'a, Postgres>> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT set_config('app.user_id', $1, true), set_config('app.user_tag', $2, true)")
        .bind(claims.sub.to_string())
        .bind(&claims.tag)
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}
