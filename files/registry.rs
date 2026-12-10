//! Windows registry read helpers for Siemens Simcenter Nx Nastran.

pub const APP_KEY: &str = "Software\\Siemens\\Siemens Simcenter Nx Nastran";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Siemens Simcenter Nx Nastran";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Siemens Simcenter Nx Nastran") },
        RegValue { name: "Version",     value: String::from("v4.6.6") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Siemens Simcenter Nx Nastran") },
        RegValue { name: "Publisher",       value: String::from("Siemens") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Siemens Simcenter Nx Nastran\\uninstall.exe\"") },
    ]
}
