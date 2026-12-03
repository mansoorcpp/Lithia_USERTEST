use lithia::{flush, node, DerivedNode, SourceNode};
use std::time::Duration;
use tokio::time::sleep;

async fn fetch_message(text: &str) -> String {
    let url = format!("https://httpbin.org/anything/{}", text);
    reqwest::get(url).await.unwrap().text().await.unwrap()
}

#[lithia::main]
async fn main() {

}
