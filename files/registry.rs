//! Windows registry read helpers for Tabprofile.

pub const APP_KEY: &str = "Software\\Tabprofile\\Tabprofile";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tabprofile";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tabprofile") },
        RegValue { name: "Version",     value: String::from("v4.7.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tabprofile") },
        RegValue { name: "Publisher",       value: String::from("Tabprofile") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tabprofile\\uninstall.exe\"") },
    ]
}
