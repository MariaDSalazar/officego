use crate::{
    App, AppWindow, Arg, Author, Choice, DialogView, FlashView, FooterAction, HardwareCard, HardwareCardRow, HardwareRow, InstallView, JobView, Link,
    MachineSummary, Notice, OfficeAppItem, Pick, PickRow, ProductItem, ProductRow, Shortcut, ShortcutRow, StepRow, UpdateView, XmlLine, XmlToken,
    engine::{self, Query, Task, TaskEvent, TaskOutcome, TaskReason, TaskStep},
    errors::{AppError, Result},
    i18n::{BASE_LANGUAGE, Texts, Unit},
    model::{Catalog, License, MachineReport, Product, Route, Selection, WarningCode, WarningLevel},
    selection::{self, DEFAULT_APPS},
    settings::{Placement, Settings, THEMES},
    system::{self, PERCENT, Taskbar},
    updates::{self, Release},
    xml,
};
use serde::Serialize;
use slint::{Color, ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel, platform::Key};
use std::{
    cell::RefCell,
    process::Command,
    rc::Rc,
    time::{Duration, Instant},
};
use tokio::sync::{mpsc, oneshot};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const FLASH: Duration = Duration::from_millis(3200);
const COPIED: Duration = Duration::from_millis(2000);
const TICK: Duration = Duration::from_secs(1);
const MB_PER_GB: f64 = 1024.0;
const SECONDS_PER_MINUTE: f64 = 60.0;
const SPEED_WINDOW: Duration = Duration::from_secs(15);
const SPEED_MINIMUM: Duration = Duration::from_secs(8);
const RELAUNCH_VARIABLE: &str = "OFFICEGO_EXE";
const RELAUNCH_ELEVATED: &str = "Start-Process -FilePath $env:OFFICEGO_EXE -Verb RunAs";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const XML_FILE: &str = "configuration.xml";
const DETAIL_SEPARATOR: &str = " · ";
const XML_FILTER: &str = "XML";
const XML_EXTENSION: &str = "xml";
const DOWNLOAD_STEPS: [TaskStep; 2] = [TaskStep::DownloadSetup, TaskStep::DownloadOffice];
const BITS: [(&str, &str); 2] = [("x64", "64"), ("x86", "32")];
macro_rules! repository {
    () => {
        "https://github.com/MariaDSalazar/officego"
    };
}
const REPOSITORY: &str = repository!();
const REPORT_ISSUE: &str = concat!(repository!(), "/issues/new");
const PROFILES: &str = "https://github.com/";
const SECURE_SCHEME: &str = "https://";
const AUTHORS: [(&str, &str, &str); 2] = [("Xynitra", "xynitra", "studio"), ("María del Carmen Salazar Torres", "MariaDSalazar", "collaborator")];
const HELP_LINKS: [(&str, &str); 2] = [("repository", REPOSITORY), ("reportIssue", REPORT_ISSUE)];
const CONTROL: &str = "Ctrl";
const SETTINGS_KEY: &str = ",";
const REFRESH_KEY: &str = "F5";
const CLOSE_KEY: &str = "Esc";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Home,
    Install,
    Activate,
    Machine,
    Tools,
    Help,
    Settings,
}

impl Screen {
    const ALL: [Screen; 7] = [Screen::Home, Screen::Install, Screen::Activate, Screen::Machine, Screen::Tools, Screen::Help, Screen::Settings];

    fn key(self) -> &'static str {
        match self {
            Screen::Home => "home",
            Screen::Install => "install",
            Screen::Activate => "activate",
            Screen::Machine => "machine",
            Screen::Tools => "tools",
            Screen::Help => "help",
            Screen::Settings => "settings",
        }
    }

    fn named(key: &str) -> Option<Screen> {
        Screen::ALL.into_iter().find(|screen| screen.key() == key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyAction {
    Go(Screen),
    Refresh,
}

/// What a key press does: Ctrl with a digit or a comma opens a screen, F5 checks the machine again.
fn key_action(key: &str, control: bool, other_modifiers: bool) -> Option<KeyAction> {
    if other_modifiers {
        return None;
    }
    if key == SharedString::from(Key::F5).as_str() {
        return (!control).then_some(KeyAction::Refresh);
    }
    if !control {
        return None;
    }
    if key == SETTINGS_KEY {
        return Some(KeyAction::Go(Screen::Settings));
    }
    key.parse::<usize>().ok().and_then(|digit| digit.checked_sub(1)).and_then(|index| Screen::ALL.get(index)).map(|screen| KeyAction::Go(*screen))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallStep {
    Version,
    Apps,
    Review,
}

impl InstallStep {
    const ALL: [InstallStep; 3] = [InstallStep::Version, InstallStep::Apps, InstallStep::Review];

    fn key(self) -> &'static str {
        match self {
            InstallStep::Version => "version",
            InstallStep::Apps => "apps",
            InstallStep::Review => "review",
        }
    }

    fn named(key: &str) -> Option<InstallStep> {
        InstallStep::ALL.into_iter().find(|step| step.key() == key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    Info,
    Warn,
    Danger,
}

impl Tone {
    fn key(self) -> &'static str {
        match self {
            Tone::Info => "info",
            Tone::Warn => "warn",
            Tone::Danger => "danger",
        }
    }
}

/// A question shown in the dialog; without `cancel` it only informs.
#[derive(Clone, Debug, Default)]
struct Ask {
    title: String,
    message: String,
    code: String,
    tone: Option<Tone>,
    confirm: String,
    cancel: String,
    input: Option<(String, String, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Download {
    percent: u32,
    done_mb: f64,
    total_mb: f64,
}

/// A task followed step by step on the screen.
#[derive(Clone, Debug)]
pub struct Job {
    task: Task,
    steps: Vec<TaskStep>,
    step: Option<TaskStep>,
    began: Vec<(TaskStep, Duration)>,
    started: Instant,
    ended: Option<Instant>,
    download: Option<Download>,
    speed: Option<f64>,
    samples: Vec<(Instant, f64)>,
    outcome: Option<TaskOutcome>,
    error: String,
}

impl Job {
    fn new(task: Task, route: Option<Route>) -> Job {
        let steps = match (&task, route) {
            (Task::Download { .. }, _) => DOWNLOAD_STEPS.to_vec(),
            (Task::Install { .. }, Some(Route::C2r)) => vec![TaskStep::DownloadSetup, TaskStep::Install, TaskStep::Verify],
            (Task::Install { .. }, _) => [DOWNLOAD_STEPS.as_slice(), &[TaskStep::Install, TaskStep::Verify]].concat(),
            _ => Vec::new(),
        };
        Job {
            task,
            steps,
            step: None,
            began: Vec::new(),
            started: Instant::now(),
            ended: None,
            download: None,
            speed: None,
            samples: Vec::new(),
            outcome: None,
            error: String::new(),
        }
    }

    fn track(&mut self, event: &TaskEvent, now: Instant) {
        match *event {
            TaskEvent::Step { step } => {
                self.step = Some(step);
                self.began.push((step, now - self.started));
                self.download = None;
                self.speed = None;
                self.samples.clear();
            }
            TaskEvent::Progress { percent, done_mb, total_mb } => {
                self.download = Some(Download { percent, done_mb, total_mb });
                self.samples.retain(|(at, _)| now - *at <= SPEED_WINDOW);
                self.samples.push((now, done_mb));
                let (first_at, first_mb) = self.samples[0];
                let span = now - first_at;
                if span >= SPEED_MINIMUM {
                    self.speed = Some((done_mb - first_mb) / span.as_secs_f64());
                }
            }
            TaskEvent::Waiting { .. } => {}
        }
    }

    fn followed(&self) -> bool {
        !self.steps.is_empty()
    }

    fn selection(&self) -> Option<&Selection> {
        match &self.task {
            Task::Install { selection } | Task::Download { selection, .. } => Some(selection),
            _ => None,
        }
    }

    fn action(&self) -> &'static str {
        if matches!(self.task, Task::Download { .. }) { "download" } else { "install" }
    }

    fn phase(&self) -> &'static str {
        match (&self.ended, &self.outcome) {
            (None, _) => "running",
            (Some(_), Some(outcome)) if outcome.ok => "done",
            (Some(_), Some(outcome)) if outcome.reason == Some(TaskReason::Stopped) => "stopped",
            _ => "failed",
        }
    }

    fn current(&self) -> Option<usize> {
        self.step.and_then(|step| self.steps.iter().position(|candidate| *candidate == step))
    }

    fn began_at(&self, step: TaskStep) -> Option<Duration> {
        self.began.iter().rev().find(|(candidate, _)| *candidate == step).map(|(_, at)| *at)
    }

    /// Seconds a step took, or has taken so far; nothing for a step not reached.
    fn seconds_of(&self, index: usize, now: Instant) -> Option<u32> {
        let began = self.began_at(self.steps[index])?;
        let ended = self.steps[index + 1..].iter().find_map(|step| self.began_at(*step)).unwrap_or_else(|| self.ended.unwrap_or(now) - self.started);
        Some(ended.saturating_sub(began).as_secs() as u32)
    }

    fn status_of(&self, index: usize) -> &'static str {
        let phase = self.phase();
        match self.current() {
            _ if phase == "done" => "done",
            Some(current) if index < current => "done",
            Some(current) if index == current => {
                if phase == "running" {
                    "now"
                } else {
                    phase
                }
            }
            _ => "pending",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum LicenseState {
    Checking,
    Read(Option<License>),
}

struct State {
    settings: Settings,
    language: String,
    catalog: Option<Catalog>,
    report: Option<MachineReport>,
    license: LicenseState,
    load_error: String,
    screen: Screen,
    install_step: InstallStep,
    selection: Selection,
    busy: bool,
    progress: Option<f64>,
    status: String,
    dialog: Option<oneshot::Sender<Option<String>>>,
    flashes: u64,
    job: Option<Job>,
    xml: String,
    previews: u64,
    update: Option<Release>,
    update_open: bool,
    update_progress: Option<f64>,
    update_error: String,
}

pub struct Controller {
    ui: slint::Weak<AppWindow>,
    texts: Rc<Texts>,
    state: RefCell<State>,
    ticker: Timer,
}

fn key_of(value: &impl Serialize) -> String {
    serde_json::to_value(value).ok().and_then(|value| value.as_str().map(String::from)).unwrap_or_default()
}

fn color(hex: &str) -> Color {
    let value = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    Color::from_rgb_u8((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}

fn strings(items: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    model(items.into_iter().map(SharedString::from).collect())
}

fn args(pairs: &[(&str, String)]) -> ModelRc<Arg> {
    model(pairs.iter().map(|(name, value)| Arg { name: (*name).into(), value: value.into() }).collect())
}

fn rows<T: Clone + 'static, R: Clone + 'static>(items: &[T], columns: usize, row: impl Fn(ModelRc<T>) -> R) -> ModelRc<R> {
    model(items.chunks(columns).map(|chunk| row(model(chunk.to_vec()))).collect())
}

fn product_item(product: &Product, build: &str, recommended: bool) -> ProductItem {
    ProductItem {
        key: product.key.as_str().into(),
        name: product.name.as_str().into(),
        abbreviation: product.abbreviation.as_str().into(),
        tint: color(&product.color),
        classic: product.route == Route::C2r,
        fits: selection::fits_machine(product, build),
        recommended,
        weight_gb: product.weight_gb as f32,
    }
}

fn hardware(title: String, subtitle: String, label: &str, tone: &str, rows: Vec<(String, String)>) -> HardwareCard {
    HardwareCard {
        title: title.into(),
        subtitle: subtitle.into(),
        label: label.into(),
        tone: tone.into(),
        rows: model(rows.into_iter().map(|(name, value)| HardwareRow { name: name.into(), value: value.into() }).collect()),
        ..HardwareCard::default()
    }
}

fn usage(card: HardwareCard, percent: u32, tone: &str, caption: String) -> HardwareCard {
    HardwareCard { has_usage: true, percent: percent as f32, usage_tone: tone.into(), caption: caption.into(), ..card }
}

fn pick(key: &str, name: &str, abbreviation: &str, tint: &str, available: bool, selected: bool) -> Pick {
    Pick { key: key.into(), name: name.into(), abbreviation: abbreviation.into(), tint: color(tint), available, selected }
}

fn xml_lines(text: &str) -> ModelRc<XmlLine> {
    let mut lines: Vec<Vec<XmlToken>> = vec![Vec::new()];
    for (kind, token) in xml::highlight(text) {
        for (index, part) in token.split('\n').enumerate() {
            if index > 0 {
                lines.push(Vec::new());
            }
            let part = part.trim_end_matches('\r');
            if !part.is_empty() {
                lines.last_mut().expect("a line is open").push(XmlToken { kind: kind.key().into(), text: part.into() });
            }
        }
    }
    model(lines.into_iter().map(|tokens| XmlLine { tokens: model(tokens) }).collect())
}

fn action(key: &str, variant: &str, enabled: bool) -> FooterAction {
    FooterAction { key: key.into(), variant: variant.into(), download: key == "installNow", enabled }
}

fn block_on<T>(future: impl Future<Output = Result<T>>) -> Result<T> {
    tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(AppError::from).and_then(|runtime| runtime.block_on(future))
}

async fn off_thread<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = oneshot::channel();
    std::thread::spawn(move || {
        let _ = sender.send(job());
    });
    receiver.await.expect("the background job answers")
}

impl Controller {
    pub fn new(ui: &AppWindow, texts: Rc<Texts>) -> Rc<Controller> {
        let settings = Settings::load();
        let language = settings.language.clone().unwrap_or_else(|| texts.pick(&sys_locale::get_locales().collect::<Vec<_>>()));
        let state = State {
            settings,
            language,
            catalog: None,
            report: None,
            license: LicenseState::Checking,
            load_error: String::new(),
            screen: Screen::Home,
            install_step: InstallStep::Version,
            selection: Selection { bits: "64".into(), apps: DEFAULT_APPS.map(String::from).to_vec(), ..Selection::default() },
            busy: false,
            progress: Some(0.0),
            status: String::new(),
            dialog: None,
            flashes: 0,
            job: None,
            xml: String::new(),
            previews: 0,
            update: None,
            update_open: false,
            update_progress: None,
            update_error: String::new(),
        };
        Rc::new(Controller { ui: ui.as_weak(), texts, state: RefCell::new(state), ticker: Timer::default() })
    }

    fn with_ui(&self, apply: impl FnOnce(&AppWindow)) {
        if let Some(ui) = self.ui.upgrade() {
            apply(&ui);
        }
    }

    pub fn t(&self, key: &str) -> String {
        self.tv(key, &[])
    }

    fn tv(&self, key: &str, values: &[(&str, String)]) -> String {
        let language = self.state.borrow().language.clone();
        self.texts.translate(&language, key, values)
    }

    fn unit(&self, unit: Unit, value: f64) -> String {
        let language = self.state.borrow().language.clone();
        self.texts.unit(&language, unit, value)
    }

    fn error_text(&self, error: &AppError) -> String {
        let value = serde_json::to_value(error).unwrap_or_default();
        let code = value["code"].as_str().unwrap_or_default();
        let detail = value["detail"].as_str().unwrap_or_default().to_string();
        self.tv(&format!("errors:{code}"), &[("detail", detail)])
    }

    pub fn spawn(self: &Rc<Self>, work: impl AsyncFnOnce(Rc<Controller>) + 'static) {
        let this = self.clone();
        slint::spawn_local(async move { work(this).await }).expect("the event loop runs");
    }

    pub fn start(self: &Rc<Self>) {
        let status = self.t("task:idle");
        let (language, check) = {
            let mut state = self.state.borrow_mut();
            state.status = status;
            (state.language.clone(), state.settings.check_updates_on_start)
        };
        self.with_ui(|ui| ui.global::<crate::I18n>().set_language(language.into()));
        self.push_about();
        self.push_settings();
        self.push_view();
        self.spawn(async |this| this.load().await);
        if check {
            self.spawn(async |this| {
                this.check_for_update().await;
            });
        }
    }

    fn push_about(&self) {
        let authors: Vec<Author> = AUTHORS
            .iter()
            .map(|(name, user, role)| Author { name: (*name).into(), user: (*user).into(), role: (*role).into(), profile: format!("{PROFILES}{user}").into() })
            .collect();
        let links: Vec<Link> =
            HELP_LINKS.iter().map(|(id, url)| Link { id: (*id).into(), url: (*url).into(), address: url.trim_start_matches(SECURE_SCHEME).into() }).collect();
        let shortcuts: Vec<Shortcut> = [
            (vec![CONTROL.to_string(), format!("1–{}", Screen::ALL.len())], "sections"),
            (vec![CONTROL.to_string(), SETTINGS_KEY.to_string()], "settings"),
            (vec![REFRESH_KEY.to_string()], "refresh"),
            (vec![CLOSE_KEY.to_string()], "close"),
        ]
        .into_iter()
        .map(|(keys, label)| Shortcut { keys: strings(keys), label: label.into() })
        .collect();
        self.with_ui(|ui| {
            let app = ui.global::<App>();
            app.set_version(env!("CARGO_PKG_VERSION").into());
            app.set_authors(model(authors));
            app.set_links(model(links));
            app.set_shortcut_rows(rows(&shortcuts, app.get_shortcut_columns() as usize, |items| ShortcutRow { items }));
        });
    }

    fn push_settings(&self) {
        let (theme, check) = {
            let state = self.state.borrow();
            (state.settings.theme.clone(), state.settings.check_updates_on_start)
        };
        let mut codes: Vec<&str> = self.texts.codes().collect();
        codes.sort_by_key(|code| (*code != BASE_LANGUAGE, *code));
        let languages: Vec<Choice> =
            codes.iter().map(|code| Choice { value: (*code).into(), label: self.t(&format!("settings:languages.{code}")).into() }).collect();
        let themes: Vec<Choice> =
            THEMES.iter().map(|theme| Choice { value: (*theme).into(), label: self.t(&format!("window:themes.{theme}")).into() }).collect();
        self.with_ui(|ui| {
            let app = ui.global::<App>();
            app.set_languages(model(languages));
            app.set_themes(model(themes));
            app.set_theme(theme.into());
            app.set_check_on_start(check);
        });
    }

    fn push_update(&self) {
        let (release, open, progress, error) = {
            let state = self.state.borrow();
            (state.update.clone(), state.update_open, state.update_progress, state.update_error.clone())
        };
        let version = release.as_ref().map(|release| release.version.clone()).unwrap_or_default();
        let label = if version.is_empty() { String::new() } else { self.tv("update:available", &[("version", version.clone())]) };
        let view = release.map_or_else(UpdateView::default, |release| {
            let versions = [("current", env!("CARGO_PKG_VERSION").to_string()), ("version", version.clone())];
            let percent = progress.unwrap_or_default() * PERCENT;
            UpdateView {
                open,
                title: self.tv("update:title", &versions[1..]).into(),
                versions: self.tv(if release.installable { "update:versions" } else { "update:portable" }, &versions).into(),
                highlights: strings(release.highlights),
                downloading: progress.is_some(),
                percent: percent as f32,
                status: if percent < PERCENT {
                    self.tv("update:downloading", &[("percent", self.unit(Unit::Percent, percent))])
                } else {
                    self.t("update:launching")
                }
                .into(),
                error: error.into(),
                action: self.t(if release.installable { "update:now" } else { "update:download" }).into(),
                notes_url: release.notes_url.into(),
            }
        });
        self.with_ui(|ui| {
            let app = ui.global::<App>();
            app.set_update_version(version.into());
            app.set_update_label(label.into());
            app.set_update(view);
        });
    }

    fn update_settings(self: &Rc<Self>, change: impl FnOnce(&mut Settings)) {
        let settings = {
            let mut state = self.state.borrow_mut();
            change(&mut state.settings);
            state.settings.clone()
        };
        if let Err(error) = settings.save() {
            self.say(&self.error_text(&AppError::from(error)), "warn");
        }
    }

    pub fn set_theme(self: &Rc<Self>, theme: &str) {
        if !THEMES.contains(&theme) {
            return;
        }
        self.update_settings(|settings| settings.theme = theme.into());
        self.with_ui(|ui| ui.global::<App>().set_theme(theme.into()));
    }

    pub fn set_language(self: &Rc<Self>, code: &str) {
        if !self.texts.codes().any(|candidate| candidate == code) {
            return;
        }
        self.update_settings(|settings| settings.language = Some(code.into()));
        let idle = {
            let mut state = self.state.borrow_mut();
            state.language = code.into();
            !state.busy
        };
        if idle {
            let status = self.t("task:idle");
            self.state.borrow_mut().status = status;
        }
        self.with_ui(|ui| ui.global::<crate::I18n>().set_language(code.into()));
        self.push_machine();
        self.push_settings();
        self.push_update();
        self.push_view();
    }

    pub fn window_placement(&self) -> Option<Placement> {
        self.state.borrow().settings.window
    }

    /// Keeps the last unmaximized place and size when the window closes maximized.
    pub fn remember_window(self: &Rc<Self>, now: Placement) {
        self.update_settings(|settings| {
            settings.window = Some(match settings.window {
                Some(before) if now.maximized => Placement { maximized: true, ..before },
                _ => now,
            })
        });
    }

    pub fn set_check_on_start(self: &Rc<Self>, on: bool) {
        self.update_settings(|settings| settings.check_updates_on_start = on);
        self.with_ui(|ui| ui.global::<App>().set_check_on_start(on));
    }

    /// Asks GitHub for a newer version; false when GitHub could not be reached.
    async fn check_for_update(self: &Rc<Self>) -> bool {
        let result = off_thread(|| block_on(updates::latest())).await;
        let reached = result.is_ok();
        {
            let mut state = self.state.borrow_mut();
            state.update = result.ok().flatten();
            let skipped = state.update.as_ref().map(|release| &release.version) == state.settings.skipped_update.as_ref();
            state.update_open |= state.update.is_some() && !skipped && !state.busy;
        }
        self.push_update();
        reached
    }

    pub async fn check_update_now(self: &Rc<Self>) {
        self.with_ui(|ui| ui.global::<App>().set_checking_update(true));
        let reached = self.check_for_update().await;
        self.with_ui(|ui| ui.global::<App>().set_checking_update(false));
        if !reached {
            return self.say(&self.t("settings:checkFailed"), "warn");
        }
        if self.state.borrow().update.is_none() {
            return self.say(&self.tv("settings:upToDate", &[("version", env!("CARGO_PKG_VERSION").to_string())]), "ok");
        }
        self.open_update();
    }

    pub fn open_update(&self) {
        {
            let mut state = self.state.borrow_mut();
            state.update_error.clear();
            state.update_open = state.update.is_some();
        }
        self.push_update();
    }

    pub fn close_update(&self) {
        {
            let mut state = self.state.borrow_mut();
            state.update_open &= state.update_progress.is_some();
        }
        self.push_update();
    }

    pub fn skip_update(self: &Rc<Self>) {
        let Some(version) = self.state.borrow().update.as_ref().map(|release| release.version.clone()) else { return };
        self.update_settings(|settings| settings.skipped_update = Some(version));
        self.state.borrow_mut().update_open = false;
        self.push_update();
    }

    fn show_update_progress(&self, done: Option<f64>) {
        self.state.borrow_mut().update_progress = done;
        self.with_ui(|ui| system::show_progress(ui.window(), done.map_or(Taskbar::Idle, |done| Taskbar::Share(done * PERCENT))));
        self.push_update();
    }

    /// Downloads the newer installer, starts it and closes so it can replace this copy.
    pub async fn install_update(self: &Rc<Self>) {
        let Some(release) = self.state.borrow().update.clone() else { return };
        if !release.installable {
            return self.open_link(&release.notes_url);
        }
        if self.state.borrow().update_progress.is_some() {
            return;
        }
        self.state.borrow_mut().update_error.clear();
        self.show_update_progress(Some(0.0));
        let (sender, mut receiver) = mpsc::unbounded_channel();
        let consumer = slint::spawn_local({
            let this = self.clone();
            async move {
                while let Some(done) = receiver.recv().await {
                    this.show_update_progress(Some(done));
                }
            }
        })
        .expect("the event loop runs");
        let result = off_thread(move || {
            let mut shown = None;
            block_on(updates::install(&release, |done| {
                let step = (done * PERCENT) as u32;
                if shown != Some(step) {
                    shown = Some(step);
                    let _ = sender.send(done);
                }
            }))
        })
        .await;
        consumer.await;
        match result {
            Ok(()) => {
                let _ = slint::quit_event_loop();
            }
            Err(error) => {
                let text = self.error_text(&error);
                self.state.borrow_mut().update_error = text;
                self.show_update_progress(None);
            }
        }
    }

    async fn refresh_all(self: &Rc<Self>) {
        if self.state.borrow().busy {
            return;
        }
        self.refresh_machine().await;
        self.refresh_license().await;
        self.say(&self.t("machine:refreshed"), "ok");
    }

    pub fn shortcut(self: &Rc<Self>, key: &str, control: bool, alt: bool, shift: bool, meta: bool) -> bool {
        match key_action(key, control, alt || shift || meta) {
            Some(KeyAction::Go(screen)) => self.go(screen.key()),
            Some(KeyAction::Refresh) => self.spawn(async |this| this.refresh_all().await),
            None => return false,
        }
        true
    }

    async fn load(self: &Rc<Self>) {
        let license = slint::spawn_local({
            let this = self.clone();
            async move { this.refresh_license().await }
        })
        .expect("the event loop runs");
        let loaded = off_thread(|| Ok::<_, AppError>((engine::query::<Catalog>(&Query::Catalog)?, engine::query::<MachineReport>(&Query::Machine)?))).await;
        let admin = match loaded {
            Ok((catalog, report)) => {
                let systems: Vec<String> = sys_locale::get_locales().collect();
                let selection = selection::adjust(
                    &catalog,
                    Selection {
                        product: report.recommendation.product.clone(),
                        language: selection::office_language_for(&catalog, &systems),
                        bits: report.machine.bits.clone(),
                        ..self.state.borrow().selection.clone()
                    },
                );
                let admin = report.machine.admin;
                let mut state = self.state.borrow_mut();
                state.catalog = Some(catalog);
                state.report = Some(report);
                state.selection = selection;
                admin
            }
            Err(error) => {
                let text = self.error_text(&error);
                self.state.borrow_mut().load_error = text.clone();
                self.with_ui(|ui| ui.global::<App>().set_load_error(text.into()));
                return;
            }
        };
        self.push_machine();
        self.push_view();
        license.await;
        if !admin {
            self.offer_admin("admin:startup").await;
        }
    }

    fn push_machine(&self) {
        let state = self.state.borrow();
        let (Some(catalog), Some(report)) = (&state.catalog, &state.report) else { return };
        let machine = &report.machine;
        let free_gb = machine.disks.iter().find(|disk| disk.system).map_or(0.0, |disk| disk.free_gb);
        let summary = MachineSummary {
            os: machine.os.as_str().into(),
            ram_gb: machine.ram_gb as f32,
            free_gb: free_gb as f32,
            admin: machine.admin,
            healthy: machine.supported && machine.admin && free_gb >= catalog.minimum_free_gb,
        };
        let product = product_item(selection::product_of(catalog, &report.recommendation.product), &machine.build, true);
        let office = report.office.as_ref().map(|office| {
            let product = catalog.products.iter().find(|product| Some(&product.key) == office.product.as_ref());
            let apps: Vec<OfficeAppItem> = catalog
                .apps
                .iter()
                .filter(|app| office.apps.contains(&app.key))
                .map(|app| OfficeAppItem {
                    key: app.key.as_str().into(),
                    name: app.name.as_str().into(),
                    abbreviation: app.abbreviation.as_str().into(),
                    tint: color(&app.color),
                })
                .collect();
            crate::InstalledOffice {
                present: true,
                has_product: product.is_some(),
                product_name: product.map(|product| product.name.as_str()).unwrap_or_default().into(),
                product_abbreviation: product.map(|product| product.abbreviation.as_str()).unwrap_or_default().into(),
                product_tint: product.map_or(Color::default(), |product| color(&product.color)),
                suite: catalog
                    .editions
                    .iter()
                    .find(|edition| Some(&edition.key) == office.edition.as_ref())
                    .map(|edition| edition.name.as_str())
                    .unwrap_or_default()
                    .into(),
                version: office.version.as_str().into(),
                bits: BITS.iter().find(|(architecture, _)| *architecture == office.architecture).map_or(office.architecture.as_str(), |(_, bits)| bits).into(),
                language: office.language.as_str().into(),
                app_names: strings(apps.iter().map(|app| app.name.to_string())),
                apps: model(apps),
                add_ons: strings(catalog.add_ons.iter().filter(|add_on| office.add_ons.contains(&add_on.key)).map(|add_on| add_on.name.clone())),
            }
        });
        let mut notices = Vec::new();
        if !report.recommendation.supported {
            notices.push(Notice { tone: "error".into(), key: "recommendation:unsupported".into(), args: args(&[]) });
        }
        for warning in report.recommendation.warnings.iter().filter(|warning| warning.code != WarningCode::DefenderOn) {
            let values = &warning.values;
            let tone = match warning.level {
                WarningLevel::Info => "info",
                WarningLevel::Warn => "warn",
                WarningLevel::Error => "error",
            };
            notices.push(Notice {
                tone: tone.into(),
                key: format!("recommendation:warnings.{}", key_of(&warning.code)).into(),
                args: args(&[
                    ("ram", self.unit(Unit::Gigabytes, values.ram_gb.unwrap_or_default())),
                    ("free", self.unit(Unit::Gigabytes, values.free_gb.unwrap_or_default())),
                    ("minimum", self.unit(Unit::Gigabytes, values.minimum_gb.unwrap_or_default())),
                    ("drive", values.drive.clone().unwrap_or_default()),
                ]),
            });
        }
        let reason = key_of(&report.recommendation.reason);
        let recommended = selection::product_of(catalog, &report.recommendation.product);
        let edition = recommended.editions.first().map(|edition| selection::edition_name(catalog, edition)).unwrap_or_default();
        let columns = self.ui.upgrade().map_or(1, |ui| ui.global::<App>().get_hardware_columns() as usize);
        let hardware = rows(&self.hardware(machine, report, catalog.minimum_free_gb), columns, |items| HardwareCardRow { items });
        drop(state);
        self.push_license();
        self.with_ui(|ui| {
            let app = ui.global::<App>();
            app.set_recommended_edition(edition.into());
            app.set_hardware_rows(hardware);
            app.set_machine(summary);
            app.set_recommended(product);
            app.set_recommendation_reason(reason.into());
            app.set_office(office.unwrap_or_default());
            app.set_notices(model(notices));
            app.set_ready(true);
        });
    }

    fn hardware(&self, machine: &crate::model::Machine, report: &MachineReport, minimum_free_gb: f64) -> Vec<HardwareCard> {
        let gb = |value: f64| self.unit(Unit::Gigabytes, value);
        let graphics = &report.graphics;
        let mut cards = vec![
            hardware(
                self.t("machine:os"),
                machine.os.clone(),
                "OS",
                "accent",
                vec![
                    (self.t("machine:build"), machine.build.clone()),
                    (self.t("machine:architecture"), machine.architecture.clone()),
                    (self.t("machine:powershell"), machine.powershell.clone()),
                ],
            ),
            usage(
                hardware(
                    self.t("machine:cpu"),
                    machine.cpu.clone(),
                    "CPU",
                    "danger",
                    vec![
                        (self.t("machine:frequency"), self.unit(Unit::Gigahertz, machine.cpu_ghz)),
                        (self.t("machine:coresThreads"), format!("{} / {}", machine.cores, machine.threads)),
                    ],
                ),
                machine.cpu_load,
                "danger",
                self.tv("machine:cpuLoad", &[("load", self.unit(Unit::Percent, f64::from(machine.cpu_load)))]),
            ),
            usage(
                hardware(
                    self.t("machine:ram"),
                    format!("{} {}", gb(machine.ram_gb), machine.ram_speed),
                    "RAM",
                    "success",
                    vec![
                        (self.t("machine:modules"), self.texts.number(&self.state.borrow().language, f64::from(machine.ram_modules), 0)),
                        (self.t("machine:available"), gb(machine.ram_free_gb)),
                    ],
                ),
                machine.ram_load,
                "success",
                self.tv("machine:ramUsed", &[("used", gb(machine.ram_gb - machine.ram_free_gb))]),
            ),
            HardwareCard {
                tint: color(&graphics.color),
                ..hardware(
                    self.t("machine:graphics"),
                    if machine.gpu.is_empty() { self.t("machine:unknownGpu") } else { machine.gpu.clone() },
                    &graphics.abbreviation,
                    "brand",
                    vec![
                        (self.t("machine:brand"), self.t(&format!("machine:brands.{}", key_of(&graphics.brand)))),
                        (self.t("machine:resolution"), machine.resolution.clone()),
                        (self.t("machine:acceleration"), self.t(if graphics.old { "machine:accelerationOff" } else { "machine:accelerationOn" })),
                    ],
                )
            },
        ];
        cards.extend(machine.disks.iter().map(|disk| {
            usage(
                hardware(
                    self.tv("machine:disk", &[("letter", disk.letter.clone())]),
                    self.t(if disk.system { "machine:systemDisk" } else { "machine:dataDisk" }),
                    &disk.letter,
                    "muted",
                    vec![(self.t("machine:capacity"), gb(disk.total_gb))],
                ),
                disk.used_percent,
                if disk.free_gb < minimum_free_gb { "danger" } else { "accent" },
                self.tv("machine:free", &[("free", gb(disk.free_gb))]),
            )
        }));
        cards
    }

    fn push_license(&self) {
        let state = self.state.borrow();
        let office = state.report.as_ref().is_some_and(|report| report.office.is_some());
        let (key, name) = match &state.license {
            LicenseState::Checking => ("checking", String::new()),
            LicenseState::Read(Some(license)) => (if license.activated { "activated" } else { "notActivated" }, self.license_detail(license)),
            LicenseState::Read(None) if office => ("unreadable", String::new()),
            LicenseState::Read(None) => ("noOffice", String::new()),
        };
        drop(state);
        self.with_ui(|ui| {
            let app = ui.global::<App>();
            app.set_license_state(key.into());
            app.set_license_name(name.into());
        });
    }

    /// The license in words: its channel and the end of its key, or Office's own name otherwise.
    fn license_detail(&self, license: &License) -> String {
        let kind = (!license.kind.is_empty()).then(|| self.t(&format!("activate:kinds.{}", license.kind)));
        let ending = (!license.last_five.is_empty()).then(|| self.tv("activate:keyEnding", &[("last", license.last_five.clone())]));
        let parts: Vec<String> = kind.into_iter().chain(ending).collect();
        if parts.is_empty() { license.name.clone() } else { parts.join(DETAIL_SEPARATOR) }
    }

    fn install_note(&self) -> String {
        let state = self.state.borrow();
        let Some(catalog) = &state.catalog else { return String::new() };
        if state.install_step == InstallStep::Review {
            return String::new();
        }
        let selection = state.selection.clone();
        let step = state.install_step;
        let route = selection::product_of(catalog, &selection.product).route;
        let size = selection::download_size_gb(catalog, &selection);
        drop(state);
        let size = self.unit(Unit::Gigabytes, size);
        if step == InstallStep::Version || route == Route::C2r {
            return self.tv("install:sizeNote", &[("size", size)]);
        }
        self.tv("install:appsNote", &[("count", (selection.apps.len() + selection.add_ons.len()).to_string()), ("size", size)])
    }

    fn footer(&self) -> (Vec<FooterAction>, Vec<FooterAction>, String) {
        let state = self.state.borrow();
        let busy = state.busy;
        let idle = !busy;
        let screen = state.screen;
        let job = state.job.as_ref().filter(|job| screen == Screen::Install && job.followed());
        let odt = state.catalog.as_ref().is_some_and(|catalog| selection::product_of(catalog, &state.selection.product).route == Route::Odt);
        let (back, forward): (Vec<FooterAction>, Vec<FooterAction>) = match job {
            Some(job) if job.ended.is_none() => {
                let downloading = DOWNLOAD_STEPS.contains(&job.step.unwrap_or(TaskStep::Install));
                let mut forward = vec![action("openFolder", "ghost", true)];
                if downloading {
                    forward.push(action("stop", "danger", true));
                }
                (Vec::new(), forward)
            }
            Some(job) => match (&job.outcome, &job.task) {
                (Some(outcome), Task::Install { .. }) if outcome.ok => {
                    (vec![action("installAnother", "ghost", idle)], vec![action("goActivate", "primary", idle)])
                }
                (Some(outcome), _) if outcome.ok => (vec![action("backToReview", "ghost", idle)], vec![action("openFolder", "primary", idle)]),
                (Some(outcome), _) if outcome.reason == Some(TaskReason::Stopped) => {
                    (vec![action("backToReview", "ghost", idle)], vec![action("resume", "primary", idle)])
                }
                _ => (vec![action("backToReview", "ghost", idle)], vec![action("retry", "primary", idle)]),
            },
            None => match screen {
                Screen::Home => (Vec::new(), vec![action("seeMachine", "ghost", idle)]),
                Screen::Activate => (Vec::new(), vec![action("checkLicense", "ghost", idle)]),
                Screen::Machine => (Vec::new(), vec![action("refresh", "ghost", idle), action("copyReport", "ghost", idle)]),
                Screen::Help => (Vec::new(), vec![action("viewCode", "ghost", idle)]),
                Screen::Install => match state.install_step {
                    InstallStep::Version => (Vec::new(), vec![action("chooseApps", "primary", idle)]),
                    InstallStep::Apps => (vec![action("backToVersion", "ghost", idle)], vec![action("review", "primary", idle)]),
                    InstallStep::Review => {
                        let mut forward = Vec::new();
                        if odt {
                            forward.push(action("downloadOnly", "ghost", idle));
                        }
                        forward.push(action("installNow", "primary", idle));
                        (vec![action("backToApps", "ghost", idle)], forward)
                    }
                },
                Screen::Tools | Screen::Settings => (Vec::new(), Vec::new()),
            },
        };
        let running_tip = job
            .filter(|job| job.ended.is_none())
            .map(|job| if DOWNLOAD_STEPS.contains(&job.step.unwrap_or(TaskStep::DownloadSetup)) { "download" } else { "install" });
        let finished = job.is_some_and(|job| job.ended.is_some());
        let status = state.status.clone();
        drop(state);
        let note = match (running_tip, finished) {
            (Some(tip), _) => self.t(&format!("progress:tips.{tip}")),
            (None, true) => String::new(),
            (None, false) if screen == Screen::Install && idle => Some(self.install_note()).filter(|note| !note.is_empty()).unwrap_or(status),
            _ => status,
        };
        (back, forward, note)
    }

    fn push_view(&self) {
        self.push_install();
        self.push_job();
        let (back, forward, note) = self.footer();
        let (busy, progress, followed) = {
            let state = self.state.borrow();
            (state.busy, state.progress, state.job.as_ref().is_some_and(|job| job.followed() && state.screen == Screen::Install))
        };
        self.with_ui(|ui| {
            let app = ui.global::<App>();
            app.set_busy(busy);
            app.set_back_actions(model(back));
            app.set_forward_actions(model(forward));
            app.set_note(note.into());
            app.set_show_bar(busy && !followed);
            app.set_progress_known(progress.is_some());
            app.set_progress(progress.unwrap_or(PERCENT) as f32);
            system::show_progress(
                ui.window(),
                match (busy, progress) {
                    (false, _) => Taskbar::Idle,
                    (true, None) => Taskbar::Working,
                    (true, Some(share)) => Taskbar::Share(share),
                },
            );
        });
    }

    fn push_install(&self) {
        let Some((product_columns, app_columns)) = self.ui.upgrade().map(|ui| {
            let app = ui.global::<App>();
            (app.get_product_columns() as usize, app.get_app_columns() as usize)
        }) else {
            return;
        };
        let state = self.state.borrow();
        let (Some(catalog), Some(report)) = (&state.catalog, &state.report) else { return };
        let selection = &state.selection;
        let product = selection::product_of(catalog, &selection.product);
        let suite = product.route == Route::C2r;
        let products: Vec<ProductItem> =
            catalog.products.iter().map(|candidate| product_item(candidate, &report.machine.build, candidate.key == report.recommendation.product)).collect();
        let pickable = selection::pickable_apps(catalog, selection);
        let included = catalog.editions.iter().find(|edition| edition.key == selection.edition).map(|edition| edition.apps.clone()).unwrap_or_default();
        let apps: Vec<Pick> = catalog
            .apps
            .iter()
            .filter(|app| !suite || included.contains(&app.key))
            .map(|app| {
                let available = suite || pickable.contains(&app.key);
                pick(&app.key, &app.name, &app.abbreviation, &app.color, available, suite || (available && selection.apps.contains(&app.key)))
            })
            .collect();
        let add_ons: Vec<Pick> = catalog
            .add_ons
            .iter()
            .filter(|add_on| selection::add_on_available(catalog, &add_on.key, &product.key))
            .map(|add_on| pick(&add_on.key, &add_on.name, &add_on.abbreviation, &add_on.color, true, selection.add_ons.contains(&add_on.key)))
            .collect();
        let editions: Vec<Choice> =
            product.editions.iter().map(|edition| Choice { value: edition.into(), label: selection::edition_name(catalog, edition).into() }).collect();
        let view = InstallView {
            step: state.install_step.key().into(),
            product: product.key.as_str().into(),
            product_name: product.name.as_str().into(),
            suite,
            edition: selection.edition.as_str().into(),
            edition_name: selection::edition_name(catalog, &selection.edition).into(),
            language: selection.language.as_str().into(),
            bits: selection.bits.as_str().into(),
            edition_names: model(editions.iter().map(|edition| edition.label.clone()).collect()),
            edition_index: product.editions.iter().position(|edition| *edition == selection.edition).map_or(-1, |index| index as i32),
            editions: model(editions),
            languages: strings(catalog.languages.iter().cloned()),
            language_names: strings(catalog.languages.iter().map(|code| self.texts.office_language(&state.language, code))),
            language_index: catalog.languages.iter().position(|code| *code == selection.language).map_or(-1, |index| index as i32),
            app_rows: rows(&apps, app_columns, |items| PickRow { items }),
            add_on_rows: rows(&add_ons, app_columns, |items| PickRow { items }),
            add_on_weight_gb: catalog.add_on_weight_gb as f32,
            download_gb: selection::download_size_gb(catalog, selection) as f32,
            chosen: strings(selection::chosen_names(catalog, selection)),
        };
        let product_rows = rows(&products, product_columns, |items| ProductRow { items });
        drop(state);
        self.with_ui(|ui| {
            let app = ui.global::<App>();
            app.set_product_rows(product_rows);
            app.set_install(view);
        });
    }

    fn size(&self, mb: f64) -> String {
        if mb >= MB_PER_GB { self.unit(Unit::Gigabytes, mb / MB_PER_GB) } else { self.unit(Unit::Megabytes, mb) }
    }

    fn job_view(&self) -> Option<JobView> {
        let state = self.state.borrow();
        let job = state.job.as_ref().filter(|job| job.followed())?;
        let catalog = state.catalog.as_ref()?;
        let selection = job.selection().unwrap_or(&state.selection);
        let product = selection::product_of(catalog, &selection.product);
        let suite = product.route == Route::C2r;
        let now = Instant::now();
        let (action, phase) = (job.action(), job.phase());
        let edition = selection::edition_name(catalog, &selection.edition);
        let choice = if suite {
            self.tv("progress:choiceSuite", &[("edition", edition)])
        } else {
            self.tv("progress:choice", &[("edition", edition), ("apps", self.texts.list(&state.language, &selection::chosen_names(catalog, selection)))])
        };
        let lead = match phase {
            "running" => self.tv(&format!("progress:leads.{action}.running"), &[("choice", choice)]),
            "done" => self.tv(
                &format!("progress:leads.{action}.done"),
                &[("folder", if let Task::Download { folder, .. } = &job.task { folder.clone() } else { String::new() })],
            ),
            "stopped" => self.t("progress:leads.stopped"),
            _ if !job.error.is_empty() => job.error.clone(),
            _ => job.outcome.as_ref().map(|outcome| self.reason_text(outcome)).unwrap_or_default(),
        };
        let detail = job.download.map(|download| {
            let (done, total) = (self.size(download.done_mb), self.size(download.total_mb));
            match job.speed.filter(|speed| *speed > 0.0) {
                None => self.tv("progress:downloaded", &[("done", done), ("total", total)]),
                Some(speed) => {
                    let seconds = (download.total_mb - download.done_mb) / speed;
                    let remaining = if seconds < SECONDS_PER_MINUTE {
                        self.t("progress:remainingSoon")
                    } else {
                        self.tv("progress:remaining", &[("count", (seconds / SECONDS_PER_MINUTE).ceil().to_string())])
                    };
                    self.tv("progress:detail", &[("done", done), ("total", total), ("speed", self.unit(Unit::Speed, speed)), ("remaining", remaining)])
                }
            }
        });
        let steps: Vec<StepRow> = job
            .steps
            .iter()
            .enumerate()
            .map(|(index, step)| {
                let status = job.status_of(index);
                let key = key_of(step);
                let hint = match (&detail, status == "now" && DOWNLOAD_STEPS.contains(step)) {
                    (Some(detail), true) => detail.clone(),
                    _ if *step == TaskStep::Install && suite => self.t("progress:steps.install.hintSuite"),
                    _ => self.t(&format!("progress:steps.{key}.hint")),
                };
                StepRow {
                    step: key.into(),
                    status: status.into(),
                    hint: hint.into(),
                    time: job.seconds_of(index, now).map(Texts::clock).unwrap_or_default().into(),
                    percent: job.download.map_or(0.0, |download| download.percent as f32),
                    show_bar: status == "now" && job.download.is_some(),
                }
            })
            .collect();
        let ring_value = match job.download {
            Some(download) => self.unit(Unit::Percent, f64::from(download.percent)),
            None => Texts::clock(job.seconds_of(job.current().unwrap_or(0), now).unwrap_or(0)),
        };
        let ring = if phase == "running" { job.step.map_or_else(|| "starting".to_string(), |step| key_of(&step)) } else { phase.to_string() };
        Some(JobView {
            active: true,
            action: action.into(),
            phase: phase.into(),
            product_name: product.name.as_str().into(),
            lead: lead.into(),
            ring_value: ring_value.into(),
            ring_caption: self.t(&format!("progress:ring.{ring}")).into(),
            percent: job.download.map_or(0.0, |download| download.percent as f32),
            known: job.download.is_some(),
            steps: model(steps),
        })
    }

    fn push_job(&self) {
        let view = self.job_view().unwrap_or_default();
        self.with_ui(|ui| ui.global::<App>().set_job(view));
    }

    fn preview_xml(self: &Rc<Self>) {
        let (serial, selection) = {
            let mut state = self.state.borrow_mut();
            let Some(catalog) = &state.catalog else { return };
            if state.install_step != InstallStep::Review || selection::product_of(catalog, &state.selection.product).route == Route::C2r {
                return;
            }
            state.previews += 1;
            state.xml.clear();
            (state.previews, state.selection.clone())
        };
        self.with_ui(|ui| {
            let app = ui.global::<App>();
            app.set_xml(model(Vec::new()));
            app.set_xml_failure(SharedString::new());
        });
        self.spawn(async move |this| {
            let result = off_thread(move || engine::query::<String>(&Query::Configuration { selection })).await;
            if this.state.borrow().previews != serial {
                return;
            }
            match result {
                Ok(text) => {
                    let lines = xml_lines(&text);
                    this.state.borrow_mut().xml = text;
                    this.with_ui(|ui| ui.global::<App>().set_xml(lines));
                }
                Err(error) => {
                    let failure = this.error_text(&error);
                    this.with_ui(|ui| ui.global::<App>().set_xml_failure(failure.into()));
                }
            }
        });
    }

    fn copy_text(self: &Rc<Self>, text: String) -> bool {
        match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(text)) {
            Ok(()) => true,
            Err(error) => {
                self.say(&self.error_text(&AppError::Clipboard(error.to_string())), "warn");
                false
            }
        }
    }

    pub async fn save_xml(self: &Rc<Self>) {
        let text = self.state.borrow().xml.clone();
        if text.is_empty() {
            return;
        }
        let dialog = rfd::AsyncFileDialog::new().set_title(self.t("install:saveXmlTitle")).set_file_name(XML_FILE).add_filter(XML_FILTER, &[XML_EXTENSION]);
        let Some(file) = dialog.save_file().await else { return };
        match std::fs::write(file.path(), text) {
            Ok(()) => self.say(&self.tv("install:xmlSaved", &[("path", file.path().display().to_string())]), "ok"),
            Err(error) => self.say(&self.error_text(&AppError::from(error)), "warn"),
        }
    }

    /// Loads the choices of a configuration.xml into Install, ready to review.
    async fn open_xml(self: &Rc<Self>) {
        let dialog = rfd::AsyncFileDialog::new().set_title(self.t("tools:openXmlTitle")).add_filter(XML_FILTER, &[XML_EXTENSION]);
        let Some(file) = dialog.pick_file().await else { return };
        let path = file.path().to_path_buf();
        let result = off_thread(move || {
            std::fs::read_to_string(path).map_err(AppError::from).and_then(|xml| engine::query::<Option<Selection>>(&Query::Selection { xml }))
        })
        .await;
        match result {
            Ok(Some(chosen)) => {
                {
                    let mut state = self.state.borrow_mut();
                    let Some(catalog) = &state.catalog else { return };
                    state.selection = selection::adjust(catalog, chosen);
                }
                self.go(Screen::Install.key());
                self.set_install_step(InstallStep::Review);
            }
            Ok(None) => self.inform(self.t("tools:openXmlTitle"), self.t("tools:openXmlUnknown"), Tone::Warn).await,
            Err(error) => self.inform(self.t("errors:title"), self.error_text(&error), Tone::Danger).await,
        }
    }

    pub fn copy_xml(self: &Rc<Self>) {
        let text = self.state.borrow().xml.clone();
        if text.is_empty() || !self.copy_text(text) {
            return;
        }
        self.with_ui(|ui| ui.global::<App>().set_xml_copied(true));
        let ui = self.ui.clone();
        Timer::single_shot(COPIED, move || {
            if let Some(ui) = ui.upgrade() {
                ui.global::<App>().set_xml_copied(false);
            }
        });
    }

    fn choose(&self, change: impl FnOnce(&mut Selection)) {
        {
            let mut state = self.state.borrow_mut();
            let Some(catalog) = &state.catalog else { return };
            let mut chosen = state.selection.clone();
            change(&mut chosen);
            state.selection = selection::adjust(catalog, chosen);
        }
        self.push_view();
    }

    pub fn choose_product(&self, key: &str) {
        self.choose(|selection| selection.product = key.into());
    }

    pub fn choose_edition(&self, key: &str) {
        self.choose(|selection| selection.edition = key.into());
    }

    pub fn choose_language(&self, code: &str) {
        self.choose(|selection| selection.language = code.into());
    }

    pub fn choose_bits(&self, bits: &str) {
        self.choose(|selection| selection.bits = bits.into());
    }

    /// The last app cannot be unticked: an installation with no apps installs nothing.
    pub fn toggle_app(&self, key: &str) {
        let apps = selection::toggle(&self.state.borrow().selection.apps, key);
        if !apps.is_empty() {
            self.choose(|selection| selection.apps = apps);
        }
    }

    pub fn toggle_add_on(&self, key: &str) {
        let add_ons = selection::toggle(&self.state.borrow().selection.add_ons, key);
        self.choose(|selection| selection.add_ons = add_ons);
    }

    pub fn install_step(self: &Rc<Self>, key: &str) {
        if let Some(step) = InstallStep::named(key).filter(|_| !self.state.borrow().busy) {
            self.set_install_step(step);
        }
    }

    pub fn go(&self, key: &str) {
        let Some(screen) = Screen::named(key) else { return };
        self.state.borrow_mut().screen = screen;
        self.with_ui(|ui| ui.global::<App>().set_screen(screen.key().into()));
        self.push_view();
    }

    pub fn cycle_theme(self: &Rc<Self>) {
        let next = self.state.borrow().settings.next_theme();
        self.set_theme(&next);
    }

    pub fn say(self: &Rc<Self>, text: &str, tone: &str) {
        let serial = {
            let mut state = self.state.borrow_mut();
            state.flashes += 1;
            state.flashes
        };
        self.with_ui(|ui| ui.global::<App>().set_flash(FlashView { visible: true, text: text.into(), tone: tone.into() }));
        let this = Rc::downgrade(self);
        Timer::single_shot(FLASH, move || {
            if let Some(this) = this.upgrade().filter(|this| this.state.borrow().flashes == serial) {
                this.with_ui(|ui| ui.global::<App>().set_flash(FlashView::default()));
            }
        });
    }

    async fn ask(&self, ask: Ask) -> Option<String> {
        let (sender, receiver) = oneshot::channel();
        self.state.borrow_mut().dialog = Some(sender);
        let (has_input, input_label, input_placeholder, expected) = ask
            .input
            .clone()
            .map_or((false, String::new(), String::new(), String::new()), |(label, placeholder, expected)| (true, label, placeholder, expected));
        let view = DialogView {
            open: true,
            title: ask.title.into(),
            message: ask.message.into(),
            lines: strings(Vec::<String>::new()),
            code: ask.code.into(),
            tone: ask.tone.unwrap_or(Tone::Info).key().into(),
            confirm: ask.confirm.into(),
            cancel: ask.cancel.into(),
            has_input,
            input_label: input_label.into(),
            input_placeholder: input_placeholder.into(),
            expected: expected.into(),
            extra_id: SharedString::new(),
            extra_label: SharedString::new(),
        };
        self.with_ui(|ui| ui.global::<App>().set_dialog(view));
        receiver.await.ok().flatten()
    }

    pub fn answer(&self, value: &str, confirmed: bool) {
        let sender = self.state.borrow_mut().dialog.take();
        self.with_ui(|ui| ui.global::<App>().set_dialog(DialogView::default()));
        if let Some(sender) = sender {
            let _ = sender.send(confirmed.then(|| value.trim().to_string()));
        }
    }

    async fn inform(&self, title: String, message: String, tone: Tone) {
        let confirm = self.t("common:ok");
        self.ask(Ask { title, message, tone: Some(tone), confirm, ..Ask::default() }).await;
    }

    async fn offer_admin(self: &Rc<Self>, message_key: &str) {
        let answer = self
            .ask(Ask {
                title: self.t("admin:title"),
                message: self.t(message_key),
                tone: Some(Tone::Warn),
                confirm: self.t("admin:relaunch"),
                cancel: self.t("common:notNow"),
                ..Ask::default()
            })
            .await;
        if answer.is_some() {
            self.relaunch_as_admin().await;
        }
    }

    pub async fn relaunch_as_admin(self: &Rc<Self>) {
        let granted = off_thread(|| -> Result<bool> {
            let exe = std::env::current_exe()?;
            let mut command = Command::new(engine::power_shell());
            command.args(["-NoProfile", "-NonInteractive", "-Command", RELAUNCH_ELEVATED]).env(RELAUNCH_VARIABLE, exe);
            #[cfg(windows)]
            command.creation_flags(CREATE_NO_WINDOW);
            Ok(command.status().map_err(AppError::power_shell)?.success())
        })
        .await;
        match granted {
            Ok(true) => std::process::exit(0),
            Ok(false) => self.inform(self.t("admin:title"), self.error_text(&AppError::AdminDeclined), Tone::Warn).await,
            Err(error) => self.inform(self.t("admin:title"), self.error_text(&error), Tone::Warn).await,
        }
    }

    async fn lacks_admin(self: &Rc<Self>) -> bool {
        if self.state.borrow().report.as_ref().is_some_and(|report| report.machine.admin) {
            return false;
        }
        self.offer_admin("admin:needed").await;
        true
    }

    pub async fn refresh_license(&self) {
        self.state.borrow_mut().license = LicenseState::Checking;
        self.push_license();
        let license = off_thread(|| engine::query::<Option<License>>(&Query::License)).await.unwrap_or(None);
        self.state.borrow_mut().license = LicenseState::Read(license);
        self.push_license();
    }

    async fn refresh_machine(&self) {
        match off_thread(|| engine::query::<MachineReport>(&Query::Machine)).await {
            Ok(report) => {
                self.state.borrow_mut().report = Some(report);
                self.push_machine();
            }
            Err(error) => self.inform(self.t("errors:title"), self.error_text(&error), Tone::Danger).await,
        }
    }

    fn describe(&self, event: &TaskEvent, step: Option<TaskStep>) -> String {
        let doing = step.map_or_else(|| self.t("task:starting"), |step| self.t(&format!("task:steps.{}", key_of(&step))));
        match *event {
            TaskEvent::Step { .. } => doing,
            TaskEvent::Progress { percent, done_mb, total_mb } => self.tv(
                "task:downloading",
                &[
                    ("percent", self.unit(Unit::Percent, f64::from(percent))),
                    ("done", self.unit(Unit::Megabytes, done_mb)),
                    ("total", self.unit(Unit::Megabytes, total_mb)),
                ],
            ),
            TaskEvent::Waiting { seconds } => self.tv("task:elapsed", &[("doing", doing), ("time", Texts::clock(seconds))]),
        }
    }

    fn on_event(&self, event: TaskEvent) {
        let step = {
            let mut state = self.state.borrow_mut();
            if let Some(job) = state.job.as_mut() {
                job.track(&event, Instant::now());
            }
            match event {
                TaskEvent::Progress { percent, .. } => state.progress = Some(f64::from(percent)),
                TaskEvent::Step { .. } => state.progress = None,
                TaskEvent::Waiting { .. } => {}
            }
            state.job.as_ref().and_then(|job| job.step)
        };
        let status = self.describe(&event, step);
        self.state.borrow_mut().status = status;
        self.push_view();
    }

    async fn perform(self: &Rc<Self>, task: Task) -> Option<TaskOutcome> {
        let route = {
            let mut state = self.state.borrow_mut();
            if state.busy {
                return None;
            }
            state.busy = true;
            state.progress = Some(0.0);
            state.catalog.as_ref().map(|catalog| selection::product_of(catalog, &state.selection.product).route)
        };
        let starting = self.t("task:starting");
        {
            let mut state = self.state.borrow_mut();
            state.status = starting;
            state.job = Some(Job::new(task.clone(), route));
        }
        let this = Rc::downgrade(self);
        self.ticker.start(TimerMode::Repeated, TICK, move || {
            if let Some(this) = this.upgrade() {
                this.push_job();
            }
        });
        self.push_view();
        let (sender, mut receiver) = mpsc::unbounded_channel();
        let consumer = slint::spawn_local({
            let this = self.clone();
            async move {
                while let Some(event) = receiver.recv().await {
                    this.on_event(event);
                }
            }
        })
        .expect("the event loop runs");
        let result = off_thread(move || engine::run(&task, |event| drop(sender.send(event)))).await;
        consumer.await;
        let followed = self.state.borrow().job.as_ref().is_some_and(Job::followed);
        let outcome = match result {
            Ok(outcome) => {
                let status = self.t(if outcome.ok { "task:done" } else { "task:failed" });
                let mut state = self.state.borrow_mut();
                state.progress = Some(if outcome.ok { 100.0 } else { 0.0 });
                state.status = status;
                if let Some(job) = state.job.as_mut() {
                    job.outcome = Some(outcome.clone());
                }
                Some(outcome)
            }
            Err(error) => {
                let text = self.error_text(&error);
                let status = self.t("task:failed");
                {
                    let mut state = self.state.borrow_mut();
                    state.progress = Some(0.0);
                    state.status = status;
                    if let Some(job) = state.job.as_mut() {
                        job.error = text.clone();
                    }
                }
                if !followed {
                    self.finish();
                    self.inform(self.t("errors:title"), text, Tone::Danger).await;
                    return None;
                }
                None
            }
        };
        self.finish();
        outcome
    }

    fn finish(&self) {
        {
            let mut state = self.state.borrow_mut();
            if let Some(job) = state.job.as_mut() {
                job.ended.get_or_insert_with(Instant::now);
            }
            state.busy = false;
        }
        self.ticker.stop();
        self.push_view();
        self.announce();
    }

    /// Tells Windows how a followed job ended when OfficeGo is not in front.
    fn announce(&self) {
        if self.ui.upgrade().is_none_or(|ui| system::focused(ui.window())) {
            return;
        }
        let (key, product) = {
            let state = self.state.borrow();
            let Some(job) = state.job.as_ref().filter(|job| job.followed()) else { return };
            let product =
                state.catalog.as_ref().zip(job.selection()).map(|(catalog, selection)| selection::product_of(catalog, &selection.product).name.clone());
            (format!("progress:notify.{}.{}", job.action(), job.phase()), product.unwrap_or_default())
        };
        system::notify(&self.tv(&key, &[("product", product)]), &self.t("progress:notify.open"));
    }

    fn reason_text(&self, outcome: &TaskOutcome) -> String {
        let (minimum, work_folder) =
            self.state.borrow().catalog.as_ref().map_or((0.0, String::new()), |catalog| (catalog.minimum_free_gb, catalog.work_folder.clone()));
        let reason = outcome.reason.map_or_else(|| "installerFailed".to_string(), |reason| key_of(&reason));
        self.tv(
            &format!("task:reasons.{reason}"),
            &[
                ("code", outcome.exit_code.map_or_else(|| "—".to_string(), |code| code.to_string())),
                ("minimum", self.unit(Unit::Gigabytes, minimum)),
                ("workFolder", work_folder),
            ],
        )
    }

    async fn explain(self: &Rc<Self>, outcome: &TaskOutcome) {
        if outcome.reason == Some(TaskReason::NotAdmin) {
            return self.offer_admin("admin:needed").await;
        }
        self.ask(Ask {
            title: self.t("task:failedTitle"),
            message: self.reason_text(outcome),
            code: outcome.detail.clone().unwrap_or_default(),
            tone: Some(Tone::Warn),
            confirm: self.t("common:ok"),
            ..Ask::default()
        })
        .await;
    }

    pub async fn repair(self: &Rc<Self>) {
        if self.lacks_admin().await {
            return;
        }
        let answer = self
            .ask(Ask {
                title: self.t("tools:repairTitle"),
                message: self.t("tools:repairConfirm"),
                confirm: self.t("tools:repairStart"),
                cancel: self.t("common:cancel"),
                ..Ask::default()
            })
            .await;
        if answer.is_none() {
            return;
        }
        let Some(outcome) = self.perform(Task::Repair).await else { return };
        if !outcome.ok {
            return self.explain(&outcome).await;
        }
        self.say(&self.t("tools:repairDone"), "ok");
    }

    pub async fn apply_key(self: &Rc<Self>) {
        if self.lacks_admin().await {
            return;
        }
        let key = self
            .ask(Ask {
                title: self.t("activate:keyTitle"),
                message: self.t("activate:keyMessage"),
                input: Some((self.t("activate:keyLabel"), "XXXXX-XXXXX-XXXXX-XXXXX-XXXXX".to_string(), String::new())),
                confirm: self.t("activate:keyApply"),
                cancel: self.t("common:cancel"),
                ..Ask::default()
            })
            .await;
        let Some(key) = key.filter(|key| !key.is_empty()) else { return };
        let Some(outcome) = self.perform(Task::ApplyKey { key }).await else { return };
        self.refresh_license().await;
        if !outcome.ok {
            return self.explain(&outcome).await;
        }
        let activated = matches!(&self.state.borrow().license, LicenseState::Read(Some(license)) if license.activated);
        self.say(&self.t(if activated { "activate:keyDone" } else { "activate:keyDonePending" }), if activated { "ok" } else { "warn" });
    }

    pub async fn uninstall(self: &Rc<Self>) {
        if self.lacks_admin().await {
            return;
        }
        let word = self.t("tools:uninstallWord");
        let answer = self
            .ask(Ask {
                title: self.t("tools:uninstallTitle"),
                message: self.tv("tools:uninstallConfirm", &[("word", word.clone())]),
                tone: Some(Tone::Danger),
                input: Some((self.tv("tools:uninstallLabel", &[("word", word.clone())]), String::new(), word.clone())),
                confirm: self.t("tools:uninstallStart"),
                cancel: self.t("common:cancel"),
                ..Ask::default()
            })
            .await;
        if answer.as_deref() != Some(word.as_str()) {
            return;
        }
        let Some(outcome) = self.perform(Task::Uninstall).await else { return };
        self.refresh_machine().await;
        self.refresh_license().await;
        if !outcome.ok {
            return self.explain(&outcome).await;
        }
        self.say(&self.t("tools:uninstallDone"), "ok");
    }

    async fn show_configuration(self: &Rc<Self>) {
        let selection = self.state.borrow().selection.clone();
        match off_thread(move || engine::query::<String>(&Query::Configuration { selection })).await {
            Ok(code) => {
                self.ask(Ask {
                    title: self.t("tools:configurationTitle"),
                    message: self.t("tools:configurationMessage"),
                    code,
                    confirm: self.t("common:close"),
                    ..Ask::default()
                })
                .await;
            }
            Err(error) => self.inform(self.t("errors:title"), self.error_text(&error), Tone::Danger).await,
        }
    }

    fn copy_report(self: &Rc<Self>) {
        let text = {
            let state = self.state.borrow();
            let (Some(report), Some(catalog)) = (&state.report, &state.catalog) else { return };
            let machine = &report.machine;
            let gb = |value: f64| self.unit(Unit::Gigabytes, value);
            let yes_no = |value: bool| self.t(if value { "common:yes" } else { "common:no" });
            let disks: Vec<String> = machine
                .disks
                .iter()
                .map(|disk| self.tv("machine:reportDisk", &[("letter", disk.letter.clone()), ("total", gb(disk.total_gb)), ("free", gb(disk.free_gb))]))
                .collect();
            self.tv(
                "machine:report",
                &[
                    ("os", machine.os.clone()),
                    ("build", machine.build.clone()),
                    ("architecture", machine.architecture.clone()),
                    ("powershell", machine.powershell.clone()),
                    ("cpu", machine.cpu.clone()),
                    ("cores", machine.cores.to_string()),
                    ("threads", machine.threads.to_string()),
                    ("ghz", self.unit(Unit::Gigahertz, machine.cpu_ghz)),
                    ("ram", gb(machine.ram_gb)),
                    ("modules", machine.ram_modules.to_string()),
                    ("ramFree", gb(machine.ram_free_gb)),
                    ("gpu", machine.gpu.clone()),
                    ("resolution", machine.resolution.clone()),
                    ("disks", disks.join("\n")),
                    ("admin", yes_no(machine.admin)),
                    ("defender", machine.defender.map_or_else(|| self.t("common:unknown"), yes_no)),
                    (
                        "office",
                        report.office.as_ref().map_or_else(
                            || self.t("machine:noOffice"),
                            |office| format!("{} {} {} {}", office.products, office.version, office.language, office.architecture),
                        ),
                    ),
                    ("recommended", selection::product_of(catalog, &report.recommendation.product).name.clone()),
                    ("reason", self.t(&format!("recommendation:reasons.{}", key_of(&report.recommendation.reason)))),
                ],
            )
        };
        if self.copy_text(text) {
            self.say(&self.t("machine:copied"), "ok");
        }
    }

    pub async fn download_offline(self: &Rc<Self>) {
        let route = {
            let state = self.state.borrow();
            let Some(catalog) = &state.catalog else { return };
            selection::product_of(catalog, &state.selection.product).route
        };
        if route == Route::C2r {
            return self.explain(&TaskOutcome { ok: false, reason: Some(TaskReason::OnlineOnly), ..TaskOutcome::default() }).await;
        }
        let Some(folder) = rfd::AsyncFileDialog::new().set_title(self.t("tools:chooseFolder")).pick_folder().await else { return };
        let selection = self.state.borrow().selection.clone();
        self.go(Screen::Install.key());
        self.perform(Task::Download { selection, folder: folder.path().to_string_lossy().into_owned() }).await;
    }

    pub async fn install(self: &Rc<Self>) {
        if self.state.borrow().catalog.is_none() || self.lacks_admin().await {
            return;
        }
        let selection = self.state.borrow().selection.clone();
        let Some(outcome) = self.perform(Task::Install { selection }).await else { return };
        if outcome.reason == Some(TaskReason::NotAdmin) {
            return self.offer_admin("admin:needed").await;
        }
        self.refresh_machine().await;
        if outcome.ok {
            self.spawn(async |this| this.refresh_license().await);
        }
    }

    pub fn choose_recommended(&self) {
        {
            let mut state = self.state.borrow_mut();
            let (Some(catalog), Some(report)) = (&state.catalog, &state.report) else { return };
            let chosen =
                selection::adjust(catalog, Selection { product: report.recommendation.product.clone(), edition: String::new(), ..state.selection.clone() });
            state.selection = chosen;
            state.install_step = InstallStep::Apps;
        }
        self.go(Screen::Install.key());
    }

    pub fn start_install(&self) {
        self.state.borrow_mut().install_step = InstallStep::Version;
        self.go(Screen::Install.key());
    }

    fn set_install_step(self: &Rc<Self>, step: InstallStep) {
        self.state.borrow_mut().install_step = step;
        self.push_view();
        self.preview_xml();
    }

    pub fn quick(self: &Rc<Self>, key: &str) {
        match key {
            "repair" => self.spawn(async |this| this.repair().await),
            "key" => self.spawn(async |this| this.apply_key().await),
            "offline" => self.spawn(async |this| this.download_offline().await),
            "configuration" => self.spawn(async |this| this.show_configuration().await),
            "openXml" => self.spawn(async |this| this.open_xml().await),
            "workFolder" => self.open_work_folder(),
            "uninstall" => self.spawn(async |this| this.uninstall().await),
            _ => {}
        }
    }

    pub fn footer_action(self: &Rc<Self>, key: &str) {
        match key {
            "seeMachine" => self.go(Screen::Machine.key()),
            "checkLicense" => self.spawn(async |this| this.refresh_license().await),
            "refresh" => self.spawn(async |this| this.refresh_machine().await),
            "copyReport" => self.copy_report(),
            "chooseApps" | "backToApps" => self.set_install_step(InstallStep::Apps),
            "backToVersion" => self.set_install_step(InstallStep::Version),
            "review" => self.set_install_step(InstallStep::Review),
            "downloadOnly" => self.spawn(async |this| this.download_offline().await),
            "installNow" => self.spawn(async |this| this.install().await),
            "stop" => self.spawn(async |_| drop(off_thread(engine::stop).await)),
            "installAnother" | "backToReview" => self.close_job(InstallStep::Review),
            "resume" | "retry" => self.spawn(async |this| this.retry_job().await),
            "openFolder" => self.open_job_folder(),
            "viewCode" => self.open_link(REPOSITORY),
            "goActivate" => {
                self.close_job(InstallStep::Version);
                self.go(Screen::Activate.key());
            }
            _ => {}
        }
    }

    async fn retry_job(self: &Rc<Self>) {
        let task = self.state.borrow().job.as_ref().map(|job| job.task.clone());
        match task {
            Some(Task::Install { .. }) => self.install().await,
            Some(task @ Task::Download { .. }) => drop(self.perform(task).await),
            _ => {}
        }
    }

    fn work_folder(&self) -> String {
        self.state.borrow().catalog.as_ref().map(|catalog| catalog.work_folder.clone()).unwrap_or_default()
    }

    fn open_work_folder(self: &Rc<Self>) {
        self.open_folder(self.work_folder());
    }

    /// The download's folder, or the work folder where an installation keeps Office and its logs.
    fn open_job_folder(self: &Rc<Self>) {
        let download = match self.state.borrow().job.as_ref().map(|job| &job.task) {
            Some(Task::Download { folder, .. }) => Some(folder.clone()),
            _ => None,
        };
        self.open_folder(download.unwrap_or_else(|| self.work_folder()));
    }

    fn open_folder(self: &Rc<Self>, folder: String) {
        if folder.is_empty() {
            return;
        }
        if let Err(error) = std::fs::create_dir_all(&folder).and_then(|()| open::that_detached(&folder)) {
            let text = self.error_text(&AppError::from(error));
            self.spawn(async move |this| this.inform(this.t("errors:title"), text, Tone::Danger).await);
        }
    }

    pub fn open_link(&self, url: &str) {
        let _ = open::that_detached(url);
    }

    fn close_job(self: &Rc<Self>, step: InstallStep) {
        self.state.borrow_mut().job = None;
        self.set_install_step(step);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::Model;

    #[test]
    fn keys_open_screens_and_check_the_machine_again() {
        let f5 = SharedString::from(Key::F5);
        assert_eq!(key_action("1", true, false), Some(KeyAction::Go(Screen::Home)));
        assert_eq!(key_action("7", true, false), Some(KeyAction::Go(Screen::Settings)));
        assert_eq!(key_action(",", true, false), Some(KeyAction::Go(Screen::Settings)));
        assert_eq!(key_action(&f5, false, false), Some(KeyAction::Refresh));
        assert_eq!(
            [
                key_action("8", true, false),
                key_action("0", true, false),
                key_action("1", false, false),
                key_action(&f5, true, false),
                key_action("1", true, true)
            ],
            [None; 5]
        );
    }

    #[test]
    fn steps_follow_the_current_one_and_keep_their_times() {
        let mut job = Job::new(Task::Install { selection: Selection::default() }, Some(Route::Odt));
        let start = job.started;
        job.track(&TaskEvent::Step { step: TaskStep::DownloadSetup }, start + Duration::from_secs(1));
        job.track(&TaskEvent::Step { step: TaskStep::DownloadOffice }, start + Duration::from_secs(4));
        let now = start + Duration::from_secs(10);
        assert_eq!((0..4).map(|index| job.status_of(index)).collect::<Vec<_>>(), ["done", "now", "pending", "pending"]);
        assert_eq!((job.seconds_of(0, now), job.seconds_of(1, now), job.seconds_of(2, now)), (Some(3), Some(6), None));
        job.ended = Some(now);
        job.outcome = Some(TaskOutcome { ok: false, reason: Some(TaskReason::Stopped), ..TaskOutcome::default() });
        assert_eq!((job.phase(), job.status_of(0), job.status_of(1)), ("stopped", "done", "stopped"));
    }

    #[test]
    fn xml_breaks_into_lines_of_tokens() {
        let lines = xml_lines("<a>\r\n  <b/>\n</a>");
        assert_eq!(lines.row_count(), 3);
        assert_eq!(lines.row_data(1).expect("second line").tokens.row_data(0).expect("indent").text, "  ");
    }
}
