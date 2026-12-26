//! Windows registry read helpers for Amazon Drive Legacy.

pub const APP_KEY: &str = "Software\\Amazon\\Amazon Drive Legacy";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Amazon Drive Legacy";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Amazon Drive Legacy") },
        RegValue { name: "Version",     value: String::from("v1.1.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Amazon Drive Legacy") },
        RegValue { name: "Publisher",       value: String::from("Amazon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Amazon Drive Legacy\\uninstall.exe\"") },
    ]
}
