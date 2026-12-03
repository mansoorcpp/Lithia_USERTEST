use lithia::{node, SourceNode};
use ui_tasks::ui;

fn main() {
    ui::run("Task B1", |ui| {
        // TODO: make a SourceNode<u32> called count that starts at 0
        // TODO: show it in the window with ui.label(&count)

        ui.button("Increment", move || {
            // TODO: add 1 to count
        });
    });
}
