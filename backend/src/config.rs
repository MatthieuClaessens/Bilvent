use dotenvy::dotenv;

pub fn init() -> (String, String, String) {
    dotenv().expect("Failed to read .env file");

    let database_url = dotenvy::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let database_user = dotenvy::var("DATABASE_USER").expect("DATABASE_USER must be set");
    let database_password = dotenvy::var("DATABASE_PASSWORD").expect("DATABASE_PASSWORD must be set");

    (database_url, database_user, database_password)

}