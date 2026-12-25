use error::Result;
pub mod api;
pub mod error;
pub mod store;

use store::Store;

#[tokio::main]
async fn main() -> Result<()> {
    let db_path = std::env::var("JH_DB_PATH").unwrap_or_else(|_| "./var/jobhunter.db".into());
    let port: u16 = std::env::var("JH_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8787);

    if db_path != ":memory:"
        && let Some(parent) = std::path::Path::new(&db_path).parent()
    {
        std::fs::create_dir_all(parent)?;
    }
    let store = Store::open(&db_path)?;

    api::serve(store, port).await
}
