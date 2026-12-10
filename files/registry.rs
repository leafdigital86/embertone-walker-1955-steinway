//! Windows registry read helpers for Embertone Walker 1955 Steinway.

pub const APP_KEY: &str = "Software\\Embertone\\Embertone Walker 1955 Steinway";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Embertone Walker 1955 Steinway";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Embertone Walker 1955 Steinway") },
        RegValue { name: "Version",     value: String::from("v3.1.6") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Embertone Walker 1955 Steinway") },
        RegValue { name: "Publisher",       value: String::from("Embertone") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Embertone Walker 1955 Steinway\\uninstall.exe\"") },
    ]
}
