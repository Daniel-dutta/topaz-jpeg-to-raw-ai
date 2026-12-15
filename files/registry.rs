//! Windows registry read helpers for Topaz Jpeg To Raw Ai.

pub const APP_KEY: &str = "Software\\Topaz\\Topaz Jpeg To Raw Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Topaz Jpeg To Raw Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Topaz Jpeg To Raw Ai") },
        RegValue { name: "Version",     value: String::from("v4.4.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Topaz Jpeg To Raw Ai") },
        RegValue { name: "Publisher",       value: String::from("Topaz") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Topaz Jpeg To Raw Ai\\uninstall.exe\"") },
    ]
}
