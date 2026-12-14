use crate::{LOG_ERROR, log_message};
use sqlx::SqlitePool;

pub(crate) async fn check_ban(
    pool: &SqlitePool,
    user_id: &str,
    ip: &str,
    id0: &str,
    origin: &str,
) -> i32 {
    let result = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (  
            SELECT 1 FROM access_bans  
            WHERE (  
                (ban_type = 'user' AND ?1 <> '' AND ban_value = ?1)  
                OR (ban_type = 'ip'   AND ?2 <> '' AND ban_value = ?2)  
                OR (ban_type = 'id0'  AND ?3 <> '' AND ban_value = ?3)  
                OR (ban_type = 'grid' AND ?4 <> '' AND ban_value = ?4)  
            )  
            AND (expires_at IS NULL OR expires_at > CURRENT_TIMESTAMP)  
        )",
    )
    .bind(user_id)
    .bind(ip)
    .bind(id0)
    .bind(origin)
    .fetch_one(pool)
    .await;

    match result {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(e) => {
            log_message(LOG_ERROR, &format!("Ban check failed: {e}"));
            -1
        }
    }
}

/// Logs unique users.
/// This enables building a moderation interface to ban users easily.
pub(crate) async fn log_user(
    pool: &SqlitePool,
    user_id: &str,
    ip: &str,
    id0: &str,
    origin: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO user_log (
            user_id,
            ip,
            id0,
            grid
        ) VALUES (?1, ?2, ?3, ?4)
        ON CONFLICT(user_id, grid) DO UPDATE SET
            last_visit = CURRENT_TIMESTAMP,
            visit_count = visit_count + 1,
            ip = excluded.ip
        "#,
    )
    .bind(user_id)
    .bind(ip)
    .bind(id0)
    .bind(origin)
    .execute(pool)
    .await?;

    Ok(())
}
