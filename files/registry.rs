//! Windows registry read helpers for Mobikin Assistant For Ios.

pub const APP_KEY: &str = "Software\\Mobikin\\Mobikin Assistant For Ios";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mobikin Assistant For Ios";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mobikin Assistant For Ios") },
        RegValue { name: "Version",     value: String::from("v4.9.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mobikin Assistant For Ios") },
        RegValue { name: "Publisher",       value: String::from("Mobikin") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mobikin Assistant For Ios\\uninstall.exe\"") },
    ]
}
