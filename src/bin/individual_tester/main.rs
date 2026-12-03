use weather_api::password::hash;

#[tokio::main]
async fn main() {
    let pass = "Password1-";
    let hashed = hash(pass.into()).await.unwrap();
    println!("{hashed}");
}
