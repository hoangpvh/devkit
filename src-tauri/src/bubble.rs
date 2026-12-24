use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use crate::modules::selection;
use crate::modules::translate::{self, PendingTranslation};
use crate::platform::permissions::accessibility_granted;
use crate::platform::selection::{selected_text, selection_end};
use crate::platform::{Anchor, HeldModifiers, InputEvent, Point, SelectedText, Size, focus, input, window};
use crate::{floating, preferences};

pub const BUBBLE_WINDOW: &str = "bubble";
const DRAG_THRESHOLD_PX: f64 = 6.0;
const MAX_SELECTION_CHARS: usize = 5000;
// Apps update their selection a moment after the mouse or key goes up.
const SELECTION_SETTLE: Duration = Duration::from_millis(80);
const AUTO_HIDE_AFTER: Duration = Duration::from_secs(5);
const CURSOR_GAP: Size = Size { width: 10.0, height: 12.0 };
const TEXT_GAP: Size = Size { width: 2.0, height: 2.0 };
const SHIFT_TAP_MAX: Duration = Duration::from_millis(400);

#[derive(Clone, Copy, PartialEq)]
enum SelectedWith {
    Mouse,
    Keyboard,
}

enum Captured {
    Known(String),
    NeedsCopy,
}

struct Offer {
    captured: Captured,
    anchor: Anchor,
}

#[derive(Default)]
pub struct BubbleState {
    generation: AtomicU64,
    mouse_down_at: Mutex<Option<Point>>,
    offer: Mutex<Option<Offer>>,
    shift_pressed_at: Mutex<Option<Instant>>,
    selecting_with_keyboard: AtomicBool,
}

pub fn start(app: &AppHandle) {
    app.manage(BubbleState::default());
    sync(app);
}

/// Listens to other apps only while the user wants the translate icon and has let DevKit read selected text.
pub fn sync(app: &AppHandle) {
    let wanted = preferences::current(app).watches_selection() && accessibility_granted();
    input::set_watching(app, wanted, on_input);
    if !wanted {
        hide(app);
    }
}

pub fn restart(app: &AppHandle) {
    input::set_watching(app, false, on_input);
    sync(app);
}

fn on_input(app: &AppHandle, event: InputEvent) {
    let state = app.state::<BubbleState>();
    if let InputEvent::ModifiersChanged(held) = event {
        on_modifiers_changed(app, held);
        return;
    }
    *state.shift_pressed_at.lock().unwrap() = None;
    match event {
        InputEvent::MouseDown { at } => {
            *state.mouse_down_at.lock().unwrap() = Some(at);
            state.selecting_with_keyboard.store(false, Ordering::Relaxed);
            hide(app);
        }
        InputEvent::MouseUp { at, multi_click } => {
            let pressed_at = state.mouse_down_at.lock().unwrap().take();
            let dragged = pressed_at.is_some_and(|down| (down.x - at.x).hypot(down.y - at.y) > DRAG_THRESHOLD_PX);
            if dragged || multi_click {
                check_selection_soon(app, SelectedWith::Mouse);
            }
        }
        InputEvent::KeyDown { selects_text } => {
            state.selecting_with_keyboard.store(selects_text, Ordering::Relaxed);
            hide(app);
        }
        InputEvent::ModifiersChanged(_) | InputEvent::Other => hide(app),
    }
}

fn on_modifiers_changed(app: &AppHandle, held: HeldModifiers) {
    let state = app.state::<BubbleState>();
    let mut shift_pressed_at = state.shift_pressed_at.lock().unwrap();
    match held {
        HeldModifiers::OnlyShift if floating::is_visible(app, BUBBLE_WINDOW) => {
            *shift_pressed_at = Some(Instant::now());
        }
        HeldModifiers::None => {
            let tapped = shift_pressed_at.take().is_some_and(|at| at.elapsed() <= SHIFT_TAP_MAX);
            drop(shift_pressed_at);
            if tapped && floating::is_visible(app, BUBBLE_WINDOW) {
                activate(app);
            } else if state.selecting_with_keyboard.swap(false, Ordering::Relaxed) {
                check_selection_soon(app, SelectedWith::Keyboard);
            }
        }
        _ => *shift_pressed_at = None,
    }
}

fn check_selection_soon(app: &AppHandle, selected_with: SelectedWith) {
    let generation = app.state::<BubbleState>().generation.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(SELECTION_SETTLE);
        let state = app.state::<BubbleState>();
        if state.generation.load(Ordering::SeqCst) != generation {
            return;
        }
        let captured = match selected_text() {
            SelectedText::Text(text) if text.chars().count() <= MAX_SELECTION_CHARS => Captured::Known(text),
            SelectedText::Text(_) | SelectedText::Empty => return,
            // Shift+arrows also moves through files, cells and lists, so without
            // readable text there is no sign that any text was selected.
            SelectedText::Unsupported if selected_with == SelectedWith::Keyboard => return,
            SelectedText::Unsupported => Captured::NeedsCopy,
        };
        let anchor = match selected_with {
            SelectedWith::Mouse => Anchor::Mouse,
            SelectedWith::Keyboard => selection_end().map_or(Anchor::Mouse, Anchor::Text),
        };
        if state.generation.load(Ordering::SeqCst) != generation {
            return;
        }
        *state.offer.lock().unwrap() = Some(Offer { captured, anchor });
        show(&app, anchor);

        thread::sleep(AUTO_HIDE_AFTER);
        if state.generation.load(Ordering::SeqCst) == generation {
            hide(&app);
        }
    });
}

fn show(app: &AppHandle, anchor: Anchor) {
    let Some(bubble) = app.get_webview_window(BUBBLE_WINDOW) else {
        return;
    };
    let gap = match anchor {
        Anchor::Mouse => CURSOR_GAP,
        Anchor::Text(_) => TEXT_GAP,
    };
    window::present_passively_near(app, &bubble, anchor, gap);
}

fn hide(app: &AppHandle) {
    let state = app.state::<BubbleState>();
    state.generation.fetch_add(1, Ordering::SeqCst);
    *state.offer.lock().unwrap() = None;
    if let Some(bubble) = app.get_webview_window(BUBBLE_WINDOW)
        && bubble.is_visible().unwrap_or(false)
    {
        window::hide_passively(&bubble);
    }
}

#[tauri::command]
pub fn bubble_activate(app: AppHandle) {
    activate(&app);
}

fn activate(app: &AppHandle) {
    let offer = app.state::<BubbleState>().offer.lock().unwrap().take();
    hide(app);
    let Some(Offer { captured, anchor }) = offer else {
        return;
    };
    let app = app.clone();
    thread::spawn(move || {
        let pending = match captured {
            Captured::Known(text) => PendingTranslation::of(Some(text)),
            Captured::NeedsCopy if !accessibility_granted() => PendingTranslation::needs_permission(),
            Captured::NeedsCopy => {
                focus::hand_back(&app);
                focus::wait_until_handed_back();
                PendingTranslation::of(selection::selected_text_via_copy(&app))
            }
        };
        translate::open_translator(&app, pending, anchor);
    });
}
