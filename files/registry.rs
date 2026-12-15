//! Windows registry read helpers for Reason Studios Friktion.

pub const APP_KEY: &str = "Software\\Reason\\Reason Studios Friktion";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Reason Studios Friktion";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Reason Studios Friktion") },
        RegValue { name: "Version",     value: String::from("v4.4.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Reason Studios Friktion") },
        RegValue { name: "Publisher",       value: String::from("Reason") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Reason Studios Friktion\\uninstall.exe\"") },
    ]
}
