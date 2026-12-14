#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod engine;
mod errors;
mod i18n;
mod model;
mod selection;
mod settings;
mod system;
mod updates;
mod xml;

slint::include_modules!();

use app::Controller;
use i18n::{Texts, Unit};
use settings::Placement;
use slint::{
    ComponentHandle, LogicalSize, Model, PhysicalPosition, SharedString,
    winit_030::{WinitWindowAccessor, winit::window::ResizeDirection},
};
use std::{rc::Rc, time::Duration};

fn wire_texts(ui: &AppWindow, texts: &Rc<Texts>) {
    let i18n = ui.global::<I18n>();
    let source = texts.clone();
    i18n.on_lookup(move |language, key, args| {
        let args: Vec<Arg> = args.iter().collect();
        let values: Vec<(&str, String)> = args.iter().map(|arg| (arg.name.as_str(), arg.value.to_string())).collect();
        source.translate(&language, &key, &values).into()
    });
    let source = texts.clone();
    i18n.on_unit(move |language, kind, value| {
        Unit::named(&kind).map_or_else(|| value.to_string(), |unit| source.unit(&language, unit, f64::from(value))).into()
    });
    let source = texts.clone();
    i18n.on_join(move |language, items| source.list(&language, &items.iter().map(|item| item.to_string()).collect::<Vec<_>>()).into());
    let source = texts.clone();
    i18n.on_language_name(move |language, code| source.office_language(&language, &code).into());
}

/// How far into the window a screen has to reach for it to count as visible.
const VISIBLE_GRIP: i32 = 48;
const EDGES: [(&str, ResizeDirection); 8] = [
    ("north", ResizeDirection::North),
    ("south", ResizeDirection::South),
    ("east", ResizeDirection::East),
    ("west", ResizeDirection::West),
    ("north-east", ResizeDirection::NorthEast),
    ("north-west", ResizeDirection::NorthWest),
    ("south-east", ResizeDirection::SouthEast),
    ("south-west", ResizeDirection::SouthWest),
];

fn wire_window(ui: &AppWindow) {
    let app = ui.global::<App>();
    let weak = ui.as_weak();
    app.on_drag(move || {
        if let Some(ui) = weak.upgrade() {
            ui.window().with_winit_window(|window| window.drag_window().ok());
        }
    });
    let weak = ui.as_weak();
    app.on_resize(move |edge| {
        let Some((_, direction)) = EDGES.iter().find(|(name, _)| *name == edge.as_str()) else { return };
        if let Some(ui) = weak.upgrade() {
            ui.window().with_winit_window(|window| window.drag_resize_window(*direction).ok());
        }
    });
    let weak = ui.as_weak();
    app.on_minimize(move || {
        if let Some(ui) = weak.upgrade() {
            ui.window().set_minimized(true);
        }
    });
    let weak = ui.as_weak();
    app.on_toggle_maximize(move || {
        if let Some(ui) = weak.upgrade() {
            let maximized = !ui.window().is_maximized();
            ui.window().set_maximized(maximized);
            ui.global::<App>().set_maximized(maximized);
        }
    });
    app.on_close(|| {
        let _ = slint::quit_event_loop();
    });
}

fn wire_actions(ui: &AppWindow, controller: &Rc<Controller>) {
    let app = ui.global::<App>();
    let this = controller.clone();
    app.on_go(move |screen: SharedString| this.go(&screen));
    let this = controller.clone();
    app.on_cycle_theme(move || this.cycle_theme());
    let this = controller.clone();
    app.on_footer_action(move |key| this.footer_action(&key));
    let this = controller.clone();
    app.on_choose_recommended(move || this.choose_recommended());
    let this = controller.clone();
    app.on_start_install(move || this.start_install());
    let this = controller.clone();
    app.on_quick(move |key| this.quick(&key));
    let this = controller.clone();
    app.on_relaunch_as_admin(move || this.spawn(async |this| this.relaunch_as_admin().await));
    let this = controller.clone();
    app.on_answer(move |value, confirmed| this.answer(&value, confirmed));
    let this = controller.clone();
    app.on_install_step(move |key| this.install_step(&key));
    let this = controller.clone();
    app.on_choose_product(move |key| this.choose_product(&key));
    let this = controller.clone();
    app.on_choose_edition(move |key| this.choose_edition(&key));
    let this = controller.clone();
    app.on_choose_language(move |code| this.choose_language(&code));
    let this = controller.clone();
    app.on_choose_bits(move |bits| this.choose_bits(&bits));
    let this = controller.clone();
    app.on_toggle_app(move |key| this.toggle_app(&key));
    let this = controller.clone();
    app.on_toggle_add_on(move |key| this.toggle_add_on(&key));
    let this = controller.clone();
    app.on_copy_xml(move || this.copy_xml());
    let this = controller.clone();
    app.on_save_xml(move || this.spawn(async |this| this.save_xml().await));
    let this = controller.clone();
    app.on_set_theme(move |theme| this.set_theme(&theme));
    let this = controller.clone();
    app.on_set_language(move |code| this.set_language(&code));
    let this = controller.clone();
    app.on_set_check_on_start(move |on| this.set_check_on_start(on));
    let this = controller.clone();
    app.on_check_update_now(move || this.spawn(async |this| this.check_update_now().await));
    let this = controller.clone();
    app.on_open_update(move || this.open_update());
    let this = controller.clone();
    app.on_close_update(move || this.close_update());
    let this = controller.clone();
    app.on_skip_update(move || this.skip_update());
    let this = controller.clone();
    app.on_install_update(move || this.spawn(async |this| this.install_update().await));
    let this = controller.clone();
    app.on_open_link(move |url| this.open_link(&url));
    let this = controller.clone();
    app.on_shortcut(move |key, control, alt, shift, meta| this.shortcut(&key, control, alt, shift, meta));
}

fn restore_placement(ui: &AppWindow, placement: Placement) {
    let window = ui.window();
    window.set_size(LogicalSize::new(placement.width, placement.height));
    window.set_position(PhysicalPosition::new(placement.x, placement.y));
    window.set_maximized(placement.maximized);
    ui.global::<App>().set_maximized(placement.maximized);
}

/// Moves the window to the main screen when the screen it was on is gone.
fn keep_on_screen(ui: &AppWindow) {
    ui.window().with_winit_window(|window| {
        let Ok(corner) = window.outer_position() else { return };
        let (x, y) = (corner.x + VISIBLE_GRIP, corner.y + VISIBLE_GRIP);
        let shown = window.available_monitors().any(|monitor| {
            let (place, size) = (monitor.position(), monitor.size());
            x >= place.x && y >= place.y && x < place.x + size.width as i32 && y < place.y + size.height as i32
        });
        if let (false, Some(primary)) = (shown, window.primary_monitor()) {
            window.set_outer_position(primary.position());
        }
    });
}

fn placement_of(ui: &AppWindow) -> Placement {
    let window = ui.window();
    let (place, size) = (window.position(), window.size().to_logical(window.scale_factor()));
    Placement { x: place.x, y: place.y, width: size.width, height: size.height, maximized: window.is_maximized() }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let texts = Rc::new(Texts::load());
    wire_texts(&ui, &texts);
    wire_window(&ui);
    let controller = Controller::new(&ui, texts);
    wire_actions(&ui, &controller);
    if let Some(placement) = controller.window_placement() {
        restore_placement(&ui, placement);
    }
    controller.start();
    ui.show()?;
    let weak = ui.as_weak();
    slint::Timer::single_shot(Duration::ZERO, move || {
        if let Some(ui) = weak.upgrade() {
            keep_on_screen(&ui);
        }
    });
    slint::run_event_loop()?;
    controller.remember_window(placement_of(&ui));
    ui.hide()
}
