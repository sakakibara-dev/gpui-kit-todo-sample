mod store;
mod theme;

use gpui_kit::component::{
    ActiveTheme, IconName, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
    label::Label,
    tab::{Tab, TabBar},
};
use gpui_kit::base::{Presence, Transition};
use gpui_kit::{prelude::FluentBuilder, *};
use std::{collections::HashSet, time::Duration};

use store::{Filter, Todo, load, save};

actions!(todo, [Quit, Clear]);

const ANIM_DURATION: Duration = Duration::from_millis(180);

struct TodoApp {
    input: Entity<InputState>,
    todos: Vec<Todo>,
    next_id: u64,
    filter: Filter,
    // 削除アニメーション中のid(完了後にtodosから除く)
    leaving: HashSet<u64>,
    focus_handle: FocusHandle,
}

impl TodoApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Todo"));

        // Enterキーで追加
        cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.submit(window, cx);
            }
        })
        .detach();

        let todos = load();
        let next_id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;

        Self {
            input,
            todos,
            next_id,
            filter: Filter::All,
            leaving: HashSet::new(),
            focus_handle: cx.focus_handle(),
        }
    }

    // 入力チェックとタスク追加
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.input.clone();
        let text = input.read(cx).value().trim().to_string();
        if !text.is_empty() {
            self.add(text, cx);
            input.update(cx, |s, cx| s.set_value("", window, cx));
        }
    }

    // タスクの追加
    fn add(&mut self, title: String, cx: &mut Context<Self>) {
        let id = self.next_id;
        self.todos.push(Todo { id, title, done: false });
        self.next_id += 1;
        self.changed(cx);
    }

    // タスクの完了・未完了の切替
    fn toggle(&mut self, id: u64, done: bool, cx: &mut Context<Self>) {
        if let Some(t) = self.todos.iter_mut().find(|t| t.id == id) {
            t.done = done;
        }
        self.changed(cx);
    }

    // スライドアウトを再生してから、実際にデータを削除する
    fn remove_animated(&mut self, ids: Vec<u64>, cx: &mut Context<Self>) {
        let ids: Vec<u64> = ids.into_iter().filter(|id| !self.leaving.contains(id)).collect();
        if ids.is_empty() {
            return;
        }
        self.leaving.extend(ids.iter().copied());
        cx.notify();

        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ANIM_DURATION).await;
            this.update(cx, |this, cx| {
                this.todos.retain(|t| !ids.contains(&t.id));
                for id in &ids {
                    this.leaving.remove(id);
                }
                this.changed(cx);
            }).ok();
        }).detach();
    }

    // todoをidで削除する
    fn remove(&mut self, id: u64, cx: &mut Context<Self>) {
        self.remove_animated(vec![id], cx);
    }

    // フィルタリングされたtodoを全て削除する
    fn clear(&mut self, _: &Clear, _: &mut Window, cx: &mut Context<Self>) {
        let ids = self.todos.iter().filter(|t| self.filter.matches(t)).map(|t| t.id).collect();
        self.remove_animated(ids, cx);
    }

    // 状態が変わったら保存して再描画を要求する
    fn changed(&mut self, cx: &mut Context<Self>) {
        save(&self.todos);
        cx.notify();
    }

    // todo一件分の表示
    fn render_item(&self, todo: &Todo, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let id = todo.id;
        let label = if todo.done {
            div().text_color(cx.theme().muted_foreground).line_through().child(todo.title.clone())
        } else {
            div().text_color(cx.theme().foreground).child(todo.title.clone())
        };

        let row = div()
            .flex()
            .items_center()
            .gap_3()
            .px_3()
            .py_2()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                Checkbox::new(("todo-check", id))
                    .checked(todo.done)
                    .on_change(cx.listener(move |this, checked: &bool, _, cx| {
                        this.toggle(id, *checked, cx);
                    })),
            )
            .child(label.flex_1())
            .child(
                Button::new(("todo-delete", id))
                    .ghost()
                    .small()
                    .icon(IconName::CircleX)
                    .on_click(cx.listener(move |this, _, _, cx| this.remove(id, cx)))
            );

        // 初回描画で0→1(フェードイン)、presentがfalseになると1→0(フェードアウト)
        let presence = Presence::new(ElementId::from(("todo", id)), !self.leaving.contains(&id))
            .transition(Transition::new(ANIM_DURATION))
            .sample(window, cx);
        row.opacity(presence.progress).into_any_element()
    }
}

impl Focusable for TodoApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

// メイン画面のビュー
impl Render for TodoApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let items: Vec<_> = self
            .todos
            .iter()
            .filter(|t| self.filter.matches(t))
            .map(|t| self.render_item(t, window, cx))
            .collect();
        // 表示中のタブに合うTodoの数
        let count = items.len();
        let empty = items.is_empty();

        div()
            .id("todo-app")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::clear))
            .flex()
            .flex_col()
            .size_full()
            .p_4()
            .gap_4()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(Label::new("Todoアプリ").text_xl())
            .child(
                div()
                    .flex()
                    .gap_3()
                    .items_center()
                    .child(
                        TabBar::new("filter")
                            .segmented()
                            .selected_index(self.filter.index())
                            .on_click(cx.listener(|this, ix: &usize, _, cx| {
                                this.filter = Filter::from_index(*ix);
                                cx.notify();
                            }))
                            .child(Tab::new().label("All"))
                            .child(Tab::new().label("Active"))
                            .child(Tab::new().label("Done")),
                )
            .child(Label::new(format!("{count} 件")).text_sm().flex_1().text_right())
            .child(
                Button::new("clear")
                    .danger()
                    .label("全て削除")
                    .on_click(|_, window, cx| {
                        window.dispatch_action(Box::new(Clear), cx);
                    })
                )
            )
            .child(
                div()
                    .id("todo-list")
                    .flex_1()
                    .overflow_y_scroll()
                    .children(items)
                    .when(empty, |this| {
                        this.child(
                            div()
                                .p_6()
                                .text_center()
                                .text_color(cx.theme().muted_foreground)
                                .child("タスクがありません"),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(Input::new(&self.input))
                    .child(
                        Button::new("add")
                            .primary()
                            .label("追加")
                            .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx))),)
                )
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        // コンポーネント初期化
        init(cx);

        // テーマの初期化
        theme::init_theme(cx);

        // Theme::change(ThemeMode::Dark, None, cx);

        // キーボードアクションの登録
        cx.bind_keys([
            KeyBinding::new("ctrl-q", Quit, None),
            KeyBinding::new("ctrl-d", Clear, None),
        ]);
        cx.on_action(|_: &Quit, cx| cx.quit());

        // ウィンドウ作成
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(360.), px(520.)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some("Todoアプリ".into()),
                ..Default::default()
            }),
            ..Default::default()
        };

        // ウィンドウを開く
        open_window(options, cx, |window, cx| {
            let view = cx.new(|cx| TodoApp::new(window, cx));
            view.focus_handle(cx).focus(window, cx);
            view
        })
        .detach_and_log_err(cx);
    });
}
