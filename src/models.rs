use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct CreateCertificate {
    pub subject: String,
    pub issuer: String,
    pub expiration: NaiveDateTime,
    pub san_entries: Vec<String>,
}

#[derive(Serialize)]
pub struct CreateResponse {
    pub id: Uuid,
}

#[derive(Serialize, Deserialize)]
pub struct UpdateCertificate {
    pub subject: String,
    pub issuer: String,
    pub expiration: NaiveDateTime,
    pub san_entries: Vec<String>,
}

#[derive(Serialize)]
pub struct Certificate {
    pub id: Uuid,
    pub subject: String,
    pub issuer: String,
    pub expiration: NaiveDateTime,
    pub san_entries: Vec<String>,
    pub updated_at: String,
}

