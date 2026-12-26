//! Windows registry read helpers for Vmware Fusion Player 13.

pub const APP_KEY: &str = "Software\\Vmware\\Vmware Fusion Player 13";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vmware Fusion Player 13";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vmware Fusion Player 13") },
        RegValue { name: "Version",     value: String::from("v1.6.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vmware Fusion Player 13") },
        RegValue { name: "Publisher",       value: String::from("Vmware") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vmware Fusion Player 13\\uninstall.exe\"") },
    ]
}
