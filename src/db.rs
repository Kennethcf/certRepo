use crate::state::AppState;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::{env, str::FromStr};
use sqlx::{Pool, Sqlite};
use uuid::Uuid;
use chrono::{Utc,Duration};
use rand::Rng;


pub async fn create_state() -> Result<AppState, Box<dyn std::error::Error>> {
    let cwd = env::current_dir()?;

    let db = format!(
        "sqlite:///{}/db.sqlite",
        cwd.to_string_lossy()
    );

    let options = SqliteConnectOptions::from_str(&db)?
        .create_if_missing(true);

    let pool = SqlitePoolOptions::new()
        .connect_with(options)
        .await?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;

    create_certificates_table(&pool).await?;
    seed_certificates(&pool).await?;

    Ok(AppState { pool })
}
pub async fn create_certificates_table(
    pool: &Pool<Sqlite>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS certificates (
            id TEXT PRIMARY KEY,
            subject TEXT NOT NULL,
            issuer TEXT NOT NULL,
            expiration TEXT NOT NULL,
            san_entries TEXT NOT NULL,
            updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        "#,
    )
    .execute(pool)
    .await?;

    println!("✓ certificates table is ready");

    Ok(())
}

pub async fn seed_certificates(pool: &Pool<Sqlite>) -> Result<(), sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM certificates"
    )
    .fetch_one(pool)
    .await?;

    if count > 0 {
        println!("Table already contains {} rows.", count);
        return Ok(());
    }

    println!("Seeding 50,000 certificates...");

    let mut tx = pool.begin().await?;
    let mut rng = rand::thread_rng();

    for i in 0..50_000 {
        let id = Uuid::new_v4().to_string();

        let roll = rng.gen_range(0..100);

        let expiration = if roll < 20 {
            Utc::now() - Duration::days(rng.gen_range(1..=365))
        } else if roll < 50 {
            Utc::now() + Duration::days(rng.gen_range(1..=30))
        } else {
            Utc::now() + Duration::days(rng.gen_range(31..=730))
        };

        sqlx::query(
            r#"
            INSERT INTO certificates (
                id,
                subject,
                issuer,
                expiration,
                san_entries,
                updated_at
            )
            VALUES (?, ?, ?, ?, ?, CURRENT_TIMESTAMP)
            "#,
        )
        .bind(id)
        .bind(format!("CN=server-{}", i))
        .bind("Self Signed")
        .bind(expiration.to_rfc3339())
        .bind(serde_json::to_string(&vec![
            format!("server{}.example.com", rng.gen_range(1..1000)),
            "localhost".to_string(),
            "127.0.0.1".to_string(),
        ]).unwrap())
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    println!("Inserted 50,000 certificates.");

    Ok(())
}