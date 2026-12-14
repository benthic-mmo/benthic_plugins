use sqlx::SqlitePool;

const ZERO_UUID: &str = "00000000-0000-0000-0000-000000000000";

pub struct Report {
    pub reporter_id: String,
    pub region_name: String,
    pub abuser_id: Option<String>,
    pub category: i32,
    pub summary: Option<String>,
    pub details: Option<String>,
}

fn normalize(value: &Option<String>) -> Option<&str> {
    value
        .as_deref()
        .filter(|s| !s.is_empty() && *s != ZERO_UUID)
}

pub async fn record_report(pool: &SqlitePool, report: &Report) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"  
        INSERT INTO abuse_reports (  
            reporter_id, region_name, abuser_id,  
            category, summary, details  
        )  
        VALUES (?, ?, ?, ?, ?, ?)  
        "#,
    )
    .bind(&report.reporter_id)
    .bind(&report.region_name)
    .bind(normalize(&report.abuser_id))
    .bind(report.category)
    .bind(normalize(&report.summary))
    .bind(normalize(&report.details))
    .execute(pool)
    .await?;

    Ok(())
}
