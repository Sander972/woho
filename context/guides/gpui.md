---
type: guide
status: active
area: gpui
tags:
  - context
  - gpui
---

# GPUI primer

Read before writing UI, entity or async code. Deeper docs: `crates/gpui/docs/contexts.md`, `crates/gpui/docs/key_dispatch.md`. Test timers: [[testing]].

## Context

- Passed as `cx`; callbacks come after `cx`.
- `App`: root context; global state, read/update entities.
- `Context<T>`: given when updating `Entity<T>`; derefs to `App` (so `&Context<T>` works where `&App` is taken).
- `AsyncApp` / `AsyncWindowContext`: from `cx.spawn` / `cx.spawn_in`; may be held across `await`.

## Window

- `window: &mut Window` comes before `cx`. Focus, action dispatch, drawing, input state.

## Entities

- `Entity<T>`: `entity_id()`, `downgrade()` → `WeakEntity<T>`, `read(cx)` → `&T`, `read_with(cx, |thing, cx| ...)`, `update(cx, |thing, cx: &mut Context<T>| ...)`, `update_in(cx, |thing, window, cx| ...)` (needs `AsyncWindowContext` or `VisualTestContext`).
- Inside closures use the inner `cx`, never the outer one (double borrow).
- Updating an entity while it is already being updated panics.
- `WeakEntity<T>`: same methods, return `anyhow::Result`. Use to break reference cycles (mutually strong handles never drop).

## Concurrency

- Entities and rendering live on one foreground thread.
- `cx.spawn(async move |cx| ...)`: foreground, `cx: &mut AsyncApp`. From `Context<T>`: `cx.spawn(async move |this, cx| ...)`, `this: WeakEntity<T>`.
- `cx.background_spawn(async move { ... })`: other threads; usually awaited by a foreground task that updates state.
- Both return `Task<R>`; dropping it cancels the work. Keep it alive by awaiting it, `detach()` / `detach_and_log_err(cx)`, or storing it in a field (cancel on drop).
- `Task::ready(value)` for an already-known value.

## Elements

- `Render` turns state into a flexbox element tree; an `Entity<T: Render>` is a "view".

```rust
struct TextWithBorder(SharedString);

impl Render for TextWithBorder {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().border_1().child(self.0.clone())
    }
}
```

- `SharedString` (`&'static str` or `Arc<str>`) implements `IntoElement`.
- `RenderOnce`: takes `self` by value and `&mut App`; with `#[derive(IntoElement)]` usable as a child. For build-and-render components.
- Style methods mirror Tailwind CSS. Conditionals: `.when(cond, |this| ...)`, `.when_some(option, |this, value| ...)`.

## Input events and actions

- `.on_click(|event, window, cx: &mut App| ...)`; to update the current entity use `cx.listener(|this: &mut T, event, window, cx| ...)`.
- Dispatch: `window.dispatch_action(SomeAction.boxed_clone(), cx)` or `focus_handle.dispatch_action(&SomeAction, window, cx)`.
- Define: `actions!(namespace, [SomeAction, AnotherAction])` for dataless actions, else `#[derive(Action)]`. Doc comments are shown to users.
- Handle: `.on_action(|action, window, cx| ...)`, usually with `cx.listener`.

## Dragging a window without a title bar

Example: `open_about_window` in `crates/woho/src/woho.rs`. On the root element:

- `.window_control_area(WindowControlArea::Drag)`: Windows (`WM_NCHITTEST` answers `HTCAPTION`).
- `.on_mouse_down(MouseButton::Left, ...)` calling `window.start_window_move()`: macOS and Linux (no-op on Windows). TODO: the About window drag is not tested there.
- `window.prevent_default()` in that listener, if the root has `track_focus`: otherwise a press moves the focus from the current button to the root.
- `.occlude()` on the container of the buttons: the drag area covers everything inside it, so without this the buttons drag instead of clicking on Windows.

## Notify and events

- `cx.notify()` after state changes that affect rendering; re-renders and fires `cx.observe` callbacks.
- `cx.emit(event)` requires `impl EventEmitter<Event> for T {}`.
- `cx.subscribe(&other, |this, other, event, cx| ...)` returns a `Subscription` (drop = unsubscribe); store in `_subscriptions: Vec<Subscription>`, usually at construction.
