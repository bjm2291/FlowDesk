use std::{thread, time::Duration};
use tauri::{AppHandle, Emitter, Manager};

pub fn start_clock(app: AppHandle) {
    // Keep the clock running when WebView2 throttles background timers.
    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(5));
        if app.get_webview_window("main").is_none() {
            break;
        }
        let _ = app.emit("schedule-reminder-tick", ());
    });
}

#[tauri::command]
pub fn desktop_schedule_notice(app: AppHandle, body: String) -> Result<bool, String> {
    #[cfg(windows)]
    return show_windows_notice(&app.config().identifier, &body);
    #[cfg(not(windows))]
    {
        let _ = (app, body);
        Ok(false)
    }
}

#[cfg(windows)]
fn show_windows_notice(app_id: &str, body: &str) -> Result<bool, String> {
    use windows::{
        core::HSTRING,
        Data::Xml::Dom::XmlDocument,
        UI::Notifications::{ToastNotification, ToastNotificationManager},
        Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_SINGLETHREADED},
    };

    let initialized = unsafe { RoInitialize(RO_INIT_SINGLETHREADED) }.is_ok();
    let result = (|| {
        let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(app_id))
            .map_err(|err| format!("Windows notification identity: {err}"))?;
        let xml = XmlDocument::new().map_err(|err| err.to_string())?;
        xml.LoadXml(&HSTRING::from(
            r#"<toast><visual><binding template="ToastGeneric"><text/><text/></binding></visual></toast>"#,
        ))
        .map_err(|err| err.to_string())?;
        let text = xml
            .GetElementsByTagName(&HSTRING::from("text"))
            .map_err(|err| err.to_string())?;
        let body: String = body.chars().filter(|c| !c.is_control()).take(240).collect();
        for (index, value) in ["日程开始提醒", body.as_str()].into_iter().enumerate() {
            let node = xml
                .CreateTextNode(&HSTRING::from(value))
                .map_err(|err| err.to_string())?;
            text.Item(index as u32)
                .and_then(|element| element.AppendChild(&node))
                .map_err(|err| format!("Windows notification text: {err}"))?;
        }
        let notification =
            ToastNotification::CreateToastNotification(&xml).map_err(|err| err.to_string())?;
        notifier
            .Show(&notification)
            .map_err(|err| format!("Windows notification delivery: {err}"))?;
        Ok(true)
    })();
    if initialized {
        unsafe { RoUninitialize() };
    }
    result
}
