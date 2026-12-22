//! Windows registry read helpers for Superagi.

pub const APP_KEY: &str = "Software\\Superagi\\Superagi";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Superagi";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Superagi") },
        RegValue { name: "Version",     value: String::from("v3.7.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Superagi") },
        RegValue { name: "Publisher",       value: String::from("Superagi") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Superagi\\uninstall.exe\"") },
    ]
}
