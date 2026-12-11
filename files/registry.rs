//! Windows registry read helpers for Delftship.

pub const APP_KEY: &str = "Software\\Delftship\\Delftship";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Delftship";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Delftship") },
        RegValue { name: "Version",     value: String::from("v1.3.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Delftship") },
        RegValue { name: "Publisher",       value: String::from("Delftship") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Delftship\\uninstall.exe\"") },
    ]
}
