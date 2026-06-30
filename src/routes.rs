use axum::{
    routing::{get, post},
    Router,
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use crate::{
    state::AppState,
};

use crate::{
    models::{
        Certificate,
        CreateCertificate,
        CreateResponse,
        UpdateCertificate,
    }
};
use sqlx::FromRow;
use uuid::Uuid;

use tower_http::cors::{Any, CorsLayer};
use axum::http::{Method, HeaderValue};



pub(crate) async fn create_certificate(
    State(state): State<AppState>,
    Json(payload): Json<CreateCertificate>,
) -> Result<(StatusCode, Json<CreateResponse>), StatusCode> {
    println!("================ CREATE CERTIFICATE ================");

    println!("Received payload:");
    println!("  Subject     : {}", payload.subject);
    println!("  Issuer      : {}", payload.issuer);
    println!("  Expiration  : {}", payload.expiration);
    println!("  SAN Entries : {:?}", payload.san_entries);

    let id = Uuid::new_v4();
    println!("Generated UUID: {}", id);

    let san_entries = match serde_json::to_string(&payload.san_entries) {
        Ok(json) => {
            println!("Serialized SAN JSON: {}", json);
            json
        }
        Err(e) => {
            eprintln!("Failed to serialize SAN entries: {:?}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    println!("Executing SQL...");
    println!("--------------------------------");
    println!("id          = {}", id);
    println!("subject     = {}", payload.subject);
    println!("issuer      = {}", payload.issuer);
    println!("expiration  = {}", payload.expiration);
    println!("san_entries = {}", san_entries);
    println!("--------------------------------");

    match sqlx::query(
        r#"
        INSERT INTO certificates
        (id, subject, issuer, expiration, san_entries)
        VALUES (?, ?, ?, ?, ?)
        "#,
    )
    .bind(id.to_string())
    .bind(&payload.subject)
    .bind(&payload.issuer)
    .bind(payload.expiration)
    .bind(&san_entries)
    .execute(&state.pool)
    .await
    {
        Ok(result) => {
            println!("Insert successful!");
            println!("Rows affected: {}", result.rows_affected());
        }
        Err(e) => {
            eprintln!("Database insert failed!");
            eprintln!("{:#?}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    }

    println!("Returning response with ID: {}", id);
    println!("===================================================");

    Ok((
        StatusCode::CREATED,
        Json(CreateResponse { id }),
    ))
}

pub(crate) async fn get_certificate(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Certificate>, StatusCode> {
    println!("GET /certificates/{}", id);

    let row = sqlx::query_as::<_, CertificateRow>(
        r#"
        SELECT
            id,
            subject,
            issuer,
            expiration,
            san_entries
        FROM certificates
        WHERE id = ?
        "#,
    )
    .bind(id.to_string())
    .fetch_optional(&state.pool)
    .await
    .map_err(|e| {
        println!("Database error: {:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;



    match row {
        Some(row) => {
            println!("Certificate row found:");
            println!("  id          : {}", row.id);
            println!("  subject     : {}", row.subject);
            println!("  issuer      : {}", row.issuer);
            println!("  expiration  : {}", row.expiration);
            println!("  san_entries : {}", row.san_entries);
            println!("  updated_at : {}", row.updated_at);


            let id = Uuid::parse_str(&row.id).map_err(|e| {
                println!("UUID parse error: {:?}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

            let san_entries: Vec<String> =
                serde_json::from_str(&row.san_entries).map_err(|e| {
                    println!("JSON parse error: {:?}", e);
                    StatusCode::INTERNAL_SERVER_ERROR
                })?;

            let cert = Certificate {
                id,
                subject: row.subject,
                issuer: row.issuer,
                expiration: row.expiration,
                san_entries,
                updated_at:row.updated_at.to_string()

            };



            Ok(Json(cert))
        }
        None => {
            println!("Certificate not found: {}", id);
            Err(StatusCode::NOT_FOUND)
        }
    }
}

pub(crate) async fn update_certificate(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateCertificate>,
) -> Result<StatusCode, StatusCode> {
    let san_entries = serde_json::to_string(&payload.san_entries)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let result = sqlx::query(
        r#"
        UPDATE certificates
        SET
            subject = ?,
            issuer = ?,
            expiration = ?,
            san_entries = ?,
            updated_at = CURRENT_TIMESTAMP
        WHERE id = ?
        "#,
    )
    .bind(&payload.subject)
    .bind(&payload.issuer)
    .bind(payload.expiration)
    .bind(san_entries)
    .bind(id.to_string())
    .execute(&state.pool)
    .await
    .map_err(|e| {
        eprintln!("Database error: {:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if result.rows_affected() == 0 {
        Err(StatusCode::NOT_FOUND)
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}

pub(crate) async fn delete_certificate(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let result = sqlx::query(
        r#"
        DELETE FROM certificates
        WHERE id = ?
        "#,
    )
    .bind(id.to_string())
    .execute(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        Err(StatusCode::NOT_FOUND)
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}

#[derive(FromRow)]
struct CertificateRow {
    id: String,
    subject: String,
    issuer: String,
    expiration: chrono::NaiveDateTime,
    san_entries: String,
    updated_at: chrono::NaiveDateTime,
}
pub(crate) async fn list_certificates(
    State(state): State<AppState>,
) -> Result<Json<Vec<Certificate>>, StatusCode> {
    println!("========== list_certificates ==========");

    let rows = sqlx::query_as::<_, CertificateRow>(
        r#"
        SELECT
            id,
            subject,
            issuer,
            expiration,
            san_entries,
            updated_at
        FROM certificates
        ORDER BY expiration ASC
        LIMIT 50000
        "#,
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|e| {
        println!("Database error: {:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    println!("Rows returned: {}", rows.len());

    let mut certs = Vec::with_capacity(rows.len());

    for row in rows {
        let id = Uuid::parse_str(&row.id).map_err(|e| {
            println!("UUID parse error: {:?}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

        let san_entries: Vec<String> = serde_json::from_str(&row.san_entries)
            .map_err(|e| {
                println!("JSON parse error: {:?}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

        certs.push(Certificate {
            id,
            subject: row.subject,
            issuer: row.issuer,
            expiration: row.expiration,
            san_entries,
            updated_at: row.updated_at.to_string(),
        });
    }

    println!("Returning {} certificates", certs.len());

    Ok(Json(certs))
}

pub fn create_router(state: AppState) -> Router {

    let cors = CorsLayer::new()
    .allow_origin(HeaderValue::from_static("https://localhost:5173"))
    .allow_methods([
        Method::GET,
        Method::POST,
        Method::PUT,
        Method::DELETE,
        Method::OPTIONS,
    ])
    .allow_headers(Any);

    Router::new()
        .route("/certificates", post(create_certificate))
        .route(
            "/certificates/{id}",
            get(get_certificate)
                .put(update_certificate)
                .delete(delete_certificate),
        )
        .route(
            "/certificates/list",
            get(list_certificates),
        )
        .with_state(state)
        .layer(cors)
}