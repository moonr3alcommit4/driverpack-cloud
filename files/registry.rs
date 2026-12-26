//! Windows registry read helpers for Driverpack Cloud.

pub const APP_KEY: &str = "Software\\Driverpack\\Driverpack Cloud";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Driverpack Cloud";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Driverpack Cloud") },
        RegValue { name: "Version",     value: String::from("v2.0.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Driverpack Cloud") },
        RegValue { name: "Publisher",       value: String::from("Driverpack") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Driverpack Cloud\\uninstall.exe\"") },
    ]
}
