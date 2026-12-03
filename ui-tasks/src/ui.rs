use std::fmt::Display;
use std::sync::Arc;

use druid::widget::{Button, Flex, Label};
use druid::{
    AppDelegate, AppLauncher, Command, Data, DelegateCtx, Env, ExtEventSink, Handled, Selector,
    Target, Widget, WidgetExt, WindowDesc,
};
use lithia::Readable;

const SET_TEXT: Selector<(usize, String)> = Selector::new("ui-tasks.set-text");

#[derive(Clone, Data)]
struct State {
    texts: Arc<Vec<String>>,
}

type Binder = Box<dyn FnOnce(ExtEventSink)>;

enum Item {
    Label(usize, Binder),
    Button(String, Arc<dyn Fn() + Send + Sync>),
}

pub struct Ui {
    items: Vec<Item>,
    labels: usize,
}

impl Ui {
    pub fn label<R>(&mut self, node: &R)
    where
        R: Readable + Clone + 'static,
        R::Value: Display,
    {
        let index = self.labels;
        self.labels += 1;
        let node = node.clone();
        let bind: Binder = Box::new(move |sink| {
            tokio::spawn(async move {
                let mut changes = node.changes();
                while let Some(value) = changes.next().await {
                    let text = (*value).to_string();
                    drop(value);
                    if sink.submit_command(SET_TEXT, (index, text), Target::Auto).is_err() {
                        break;
                    }
                }
            });
        });
        self.items.push(Item::Label(index, bind));
    }

    pub fn button(&mut self, text: &str, on_click: impl Fn() + Send + Sync + 'static) {
        self.items.push(Item::Button(text.to_string(), Arc::new(on_click)));
    }
}

struct Delegate;

impl AppDelegate<State> for Delegate {
    fn command(
        &mut self,
        _ctx: &mut DelegateCtx,
        _target: Target,
        cmd: &Command,
        data: &mut State,
        _env: &Env,
    ) -> Handled {
        match cmd.get(SET_TEXT) {
            Some((index, text)) => {
                let mut texts = (*data.texts).clone();
                texts[*index] = text.clone();
                data.texts = Arc::new(texts);
                Handled::Yes
            }
            None => Handled::No,
        }
    }
}

pub fn run(title: &str, build: impl FnOnce(&mut Ui)) {
    let runtime = tokio::runtime::Runtime::new().expect("could not start tokio");
    let _guard = runtime.enter();

    let mut ui = Ui { items: Vec::new(), labels: 0 };
    build(&mut ui);

    let mut column = Flex::column();
    let mut binders = Vec::new();
    for item in ui.items {
        match item {
            Item::Label(index, bind) => {
                column.add_child(
                    Label::new(move |state: &State, _: &Env| state.texts[index].clone())
                        .with_text_size(18.0),
                );
                binders.push(bind);
            }
            Item::Button(text, on_click) => {
                column.add_child(Button::new(text).on_click(move |_, _: &mut State, _| on_click()));
            }
        }
        column.add_spacer(10.0);
    }

    let window = WindowDesc::new(column.padding(20.0).center())
        .title(title)
        .window_size((600.0, 320.0));
    let launcher = AppLauncher::with_window(window).delegate(Delegate);
    let sink = launcher.get_external_handle();
    for bind in binders {
        bind(sink.clone());
    }
    launcher
        .launch(State { texts: Arc::new(vec![String::new(); ui.labels]) })
        .expect("could not open the window");
}
