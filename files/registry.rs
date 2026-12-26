//! Windows registry read helpers for Sticky Password Teams.

pub const APP_KEY: &str = "Software\\Sticky\\Sticky Password Teams";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sticky Password Teams";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sticky Password Teams") },
        RegValue { name: "Version",     value: String::from("v4.5.5") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sticky Password Teams") },
        RegValue { name: "Publisher",       value: String::from("Sticky") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sticky Password Teams\\uninstall.exe\"") },
    ]
}
