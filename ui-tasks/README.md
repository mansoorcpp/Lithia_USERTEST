# Task B: Lithia in a window

Same idea as Task A, but the values show up in a small window instead of the terminal.
You only write Lithia code. The window is already set up for you:

- `ui.label(&node)` shows a node in the window and updates when the node changes
- `ui.button("text", move || { ... })` adds a button that runs your code on click

The tasks are in `src/bin/b1.rs`, `b2.rs` and `b3.rs`. Look for the TODOs.

## Running it

If you have Rust installed (Windows, macOS, or Linux with `libgtk-3-dev`):

    cargo run --bin b1

With Docker instead (works on any machine, also headless):

    ./run.sh run 1        (Windows: .\run.ps1 run 1)

The first run builds the image, which takes a few minutes. Then open
http://localhost:6080/vnc.html?autoconnect=1&resize=scale&reconnect=1 in a browser to see the window.
Edit the files on your own machine, stop the app with Ctrl+C, and run it again.

`./run.sh stop` stops the container, `./run.sh clean` removes the container and the image.
