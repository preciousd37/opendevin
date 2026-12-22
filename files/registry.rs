//! Windows registry read helpers for Opendevin.

pub const APP_KEY: &str = "Software\\Opendevin\\Opendevin";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Opendevin";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Opendevin") },
        RegValue { name: "Version",     value: String::from("v3.5.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Opendevin") },
        RegValue { name: "Publisher",       value: String::from("Opendevin") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Opendevin\\uninstall.exe\"") },
    ]
}
