use weather_api::hash::pass_hash;

#[tokio::main]
async fn main() {
    let pass = "Password1-";
    let hashed = pass_hash(pass.into()).await.unwrap();
    println!("{hashed}");
}
