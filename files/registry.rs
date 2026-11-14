//! Windows registry read helpers for Landr Studio.

pub const APP_KEY: &str = "Software\\Landr\\Landr Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Landr Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Landr Studio") },
        RegValue { name: "Version",     value: String::from("v1.2.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Landr Studio") },
        RegValue { name: "Publisher",       value: String::from("Landr") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Landr Studio\\uninstall.exe\"") },
    ]
}
