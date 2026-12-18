use cxx_qt_build::{CxxQtBuilder, QmlModule};
use std::fs;

fn main() {
    // Języki: każdy plik qml/lang/Lang_<kod>.qml jest wykrywany automatycznie.
    println!("cargo:rerun-if-changed=qml/lang");
    let mut langs: Vec<String> = fs::read_dir("qml/lang")
        .expect("brak katalogu qml/lang")
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().into_string().ok()?;
            let code = n.strip_prefix("Lang_")?.strip_suffix(".qml")?.to_string();
            Some(code)
        })
        .collect();
    langs.sort();
    println!("cargo:rustc-env=THOR_LANGS={}", langs.join(","));

    let mut module = QmlModule::new("pl.thor230")
        .qml_file("qml/Main.qml")
        .qml_file("qml/EffectPage.qml")
        .qml_file("qml/PerKeyPage.qml")
        .qml_file("qml/KeysPage.qml")
        .qml_file("qml/KeyboardView.qml")
        .qml_file("qml/InfoPage.qml")
        .qml_file("qml/SettingsPage.qml")
        .qml_file("qml/ProfilesPage.qml")
        .qml_file("qml/UpdateChecker.qml")
        .qml_file("qml/ColorSwatch.qml");
    for code in &langs {
        module = module.qml_file(format!("qml/lang/Lang_{code}.qml"));
    }
    // cpp/app.cpp: QApplication + ikona w zasobniku (Qt Widgets) i jedna kopia programu (Qt Network)
    let builder = CxxQtBuilder::new_qml_module(module)
        .files(["src/bridge.rs"])
        .qt_module("Widgets")
        .qt_module("Network")
        .cpp_files(["cpp/trayhelper.h", "cpp/app.cpp"]);
    // MSVC czyta pliki źródłowe w stronie kodowej systemu (np. Windows-1252). qmlcachegen z Qt 6.8
    // zamienia część QML (np. nazwy efektów w qml/lang/Lang_*.qml) na C++ z napisami w UTF-8 -
    // bez /utf-8 polskie znaki psułyby się („OddychajÄ…cy”). Qt we własnym CMake robi to samo.
    let builder = unsafe {
        builder.cc_builder(|cc| {
            if cc.get_compiler().is_like_msvc() {
                cc.flag("/utf-8");
            }
        })
    };
    builder.build();
}
