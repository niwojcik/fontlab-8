//! Windows registry read helpers for Fontlab 8.

pub const APP_KEY: &str = "Software\\Fontlab\\Fontlab 8";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fontlab 8";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fontlab 8") },
        RegValue { name: "Version",     value: String::from("v4.8.15") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fontlab 8") },
        RegValue { name: "Publisher",       value: String::from("Fontlab") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fontlab 8\\uninstall.exe\"") },
    ]
}
