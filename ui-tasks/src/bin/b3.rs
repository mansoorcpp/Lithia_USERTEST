use lithia::{node, DerivedNode, SourceNode};
use ui_tasks::ui;

async fn fetch_id() -> String {
    let body = reqwest::get("https://httpbin.org/uuid")
        .await
        .expect("request failed")
        .text()
        .await
        .expect("could not read the response");
    body.split('"').nth(3).unwrap_or("no id in response").to_string()
}

fn main() {
    ui::run("Task B3", |ui| {
        let clicks: SourceNode<u32> = node!(0);
        ui.label(&clicks);

        // TODO: make a DerivedNode<String> called id that calls fetch_id() every time clicks changes
        //       (before the first click it should not fetch anything), and show it

        ui.button("Fetch", move || clicks.set(*clicks.get() + 1));
    });
}
