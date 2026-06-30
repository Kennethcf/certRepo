mod db;
mod handlers;
mod models;
mod routes;
mod state;

use routes::create_router;
use axum_server::tls_rustls::RustlsConfig;
use rustls::crypto::ring::default_provider;


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    default_provider()
        .install_default()
        .expect("Failed to install CryptoProvider");


    let state = db::create_state().await?;

    let app = create_router(state);

    let config = RustlsConfig::from_pem_file(
        "cert.pem",
        "key.pem",
    )
    .await
    .unwrap();

    println!("Listening on 8443");

    axum_server::bind_rustls( "127.0.0.1:8443".parse().unwrap(), config)
    .serve(app.into_make_service())
    .await
    .unwrap();

    Ok(())
}