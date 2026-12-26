//! Windows registry read helpers for Amd Adrenalin Edition 24.

pub const APP_KEY: &str = "Software\\Amd\\Amd Adrenalin Edition 24";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Amd Adrenalin Edition 24";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Amd Adrenalin Edition 24") },
        RegValue { name: "Version",     value: String::from("v3.5.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Amd Adrenalin Edition 24") },
        RegValue { name: "Publisher",       value: String::from("Amd") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Amd Adrenalin Edition 24\\uninstall.exe\"") },
    ]
}
