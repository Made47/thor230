//! thor-gui – panel podświetlenia Genesis Thor 230 TKL Wireless (Rust + Qt 6 / QML).

// Windows: aplikacja okienkowa, bez okna konsoli.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod bridge;
mod settings;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

fn main() {
    #[cfg(unix)]
    if unsafe { libc_geteuid() } == 0 {
        eprintln!("Uruchom GUI bez sudo (dostęp daje reguła udev z TAG+=\"uaccess\").");
    }
    // Bez ustawionego stylu Qt Quick Controls użyj Fusion (zgodny z paletą systemu, także ciemną).
    // Plasma ustawia QT_QUICK_CONTROLS_STYLE=org.kde.desktop - wtedy zostaje styl KDE.
    if std::env::var_os("QT_QUICK_CONTROLS_STYLE").is_none() {
        std::env::set_var("QT_QUICK_CONTROLS_STYLE", "Fusion");
    }
    let mut app = QGuiApplication::new();
    if let Some(app) = app.as_mut() {
        app.set_application_name(&QString::from("thor-gui"));
    }
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/pl/thor230/qml/Main.qml"));
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
}

#[cfg(unix)]
extern "C" {
    #[link_name = "geteuid"]
    fn libc_geteuid() -> u32;
}
