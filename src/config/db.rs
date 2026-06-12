use mongodb::{Client, Database, options::ClientOptions};
use std::env;

pub async fn init_db() -> Result<Database, mongodb::error::Error> {
    let uri = env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let client_options = ClientOptions::parse(uri).await?;
    let client = Client::with_options(client_options)?;
    
    let db_name = env::var("MONGODB_DATABASE").unwrap_or_else(|_| "sla_system".to_string());
    let db = client.database(&db_name);
    
    println!("Successfully connected to MongoDB database: {}", db_name);
    Ok(db)
}
