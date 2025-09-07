use message_box::start;

#[tokio::main]
async fn main() {
    println!("Hello, world!");

    start().await;
}
