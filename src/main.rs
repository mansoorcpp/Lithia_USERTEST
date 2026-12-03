use lithia::{
    flush,
    node,
    DerivedNode,
    SourceNode,
};
use std::time::Duration;
use tokio::time::sleep;

async fn delayed_value() -> i32 {
    sleep(Duration::from_secs(2)).await;
    42
}

#[lithia::main]
async fn main() {

}