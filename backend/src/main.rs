mod domain;
mod config;

use sea_orm::*;

#[tokio::main]
async fn main() {
    println!("

      █████▄ ▄▄ ▄▄   ▄▄ ▄▄ ▄▄▄▄▄ ▄▄  ▄▄ ▄▄▄▄▄▄
      ██▄▄██ ██ ██   ██▄██ ██▄▄  ███▄██   ██
      ██▄▄█▀ ██ ██▄▄▄ ▀█▀  ██▄▄▄ ██ ▀██   ██
Inventory, quoting & invoicing engine · Backend v1.0
            Author: Matthieu CLAESSENS
                                         ");
    let (database_url, database_user, database_password) = config::init();

    let db = Database::connect(&database_url).await.expect("Failed to connect to the database");

    println!("Connected to the database");
    let _ = db;


    }