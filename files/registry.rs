//! Windows registry read helpers for Braintrust Data.

pub const APP_KEY: &str = "Software\\Braintrust\\Braintrust Data";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Braintrust Data";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Braintrust Data") },
        RegValue { name: "Version",     value: String::from("v3.6.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Braintrust Data") },
        RegValue { name: "Publisher",       value: String::from("Braintrust") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Braintrust Data\\uninstall.exe\"") },
    ]
}
