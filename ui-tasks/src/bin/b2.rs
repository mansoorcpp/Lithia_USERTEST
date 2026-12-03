use lithia::{node, DerivedNode, SourceNode};
use ui_tasks::ui;

fn main() {
    ui::run("Task B2", |ui| {
        let count: SourceNode<u32> = node!(0);
        ui.label(&count);

        // TODO: make a DerivedNode<u32> called doubled that is always count * 2, and show it
        // TODO: make a DerivedNode<String> that uses both count and doubled,
        //       so the window shows e.g. "3 + 6 = 9", and show it

        ui.button("Increment", move || count.set(*count.get() + 1));
    });
}
