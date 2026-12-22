//! Windows registry read helpers for Mlflow Tracing.

pub const APP_KEY: &str = "Software\\Mlflow\\Mlflow Tracing";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mlflow Tracing";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mlflow Tracing") },
        RegValue { name: "Version",     value: String::from("v3.3.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mlflow Tracing") },
        RegValue { name: "Publisher",       value: String::from("Mlflow") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mlflow Tracing\\uninstall.exe\"") },
    ]
}
