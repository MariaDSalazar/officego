use crate::updates;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::winit_030::WinitWindowAccessor;
use std::cell::OnceCell;
use windows::{
    Data::Xml::Dom::IXmlNode,
    UI::Notifications::{ToastNotification, ToastNotificationManager, ToastTemplateType},
    Win32::{
        Foundation::HWND,
        System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx},
        UI::Shell::{ITaskbarList3, TBPF_INDETERMINATE, TBPF_NOPROGRESS, TaskbarList},
    },
    core::{HSTRING, Interface},
};

/// The identifier the installer registers for Windows notifications.
const APP_ID: &str = "dev.officego.app";
/// The identifier a portable copy borrows, since it registers none of its own.
const POWERSHELL_APP_ID: &str = r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe";
const TASKBAR_TOTAL: u64 = 1000;
pub const PERCENT: f64 = 100.0;

pub enum Taskbar {
    Idle,
    Working,
    Share(f64),
}

thread_local! {
    static TASKBAR: OnceCell<Option<ITaskbarList3>> = const { OnceCell::new() };
}

fn com() {
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}

fn hwnd(window: &slint::Window) -> Option<HWND> {
    window
        .with_winit_window(|winit| match winit.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(HWND(handle.hwnd.get() as *mut _)),
            _ => None,
        })
        .flatten()
}

fn taskbar() -> Option<ITaskbarList3> {
    com();
    let taskbar: ITaskbarList3 = unsafe { CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER) }.ok()?;
    unsafe { taskbar.HrInit() }.ok()?;
    Some(taskbar)
}

/// The taskbar button as a progress bar, with the share in percent.
pub fn show_progress(window: &slint::Window, state: Taskbar) {
    let Some(hwnd) = hwnd(window) else { return };
    TASKBAR.with(|cell| {
        let Some(taskbar) = cell.get_or_init(taskbar) else { return };
        let _ = unsafe {
            match state {
                Taskbar::Idle => taskbar.SetProgressState(hwnd, TBPF_NOPROGRESS),
                Taskbar::Working => taskbar.SetProgressState(hwnd, TBPF_INDETERMINATE),
                Taskbar::Share(share) => taskbar.SetProgressValue(hwnd, (share.clamp(0.0, PERCENT) / PERCENT * TASKBAR_TOTAL as f64) as u64, TASKBAR_TOTAL),
            }
        };
    });
}

pub fn focused(window: &slint::Window) -> bool {
    window.with_winit_window(|winit| winit.has_focus()).unwrap_or(true)
}

fn toast(title: &str, body: &str) -> windows::core::Result<()> {
    com();
    let content = ToastNotificationManager::GetTemplateContent(ToastTemplateType::ToastText02)?;
    let texts = content.GetElementsByTagName(&HSTRING::from("text"))?;
    for (index, text) in [title, body].into_iter().enumerate() {
        texts.Item(index as u32)?.AppendChild(&content.CreateTextNode(&HSTRING::from(text))?.cast::<IXmlNode>()?)?;
    }
    let id = if updates::installed() { APP_ID } else { POWERSHELL_APP_ID };
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(id))?.Show(&ToastNotification::CreateToastNotification(&content)?)
}

/// A Windows notification; it is left out silently when Windows refuses it.
pub fn notify(title: &str, body: &str) {
    let _ = toast(title, body);
}
