use dotenv::dotenv;
use std::env;
fn main() {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    println!("Hello, world!   database_url={}",database_url);
}
