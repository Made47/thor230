import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import pl.thor230

ScrollView {
    id: page
    function t(s) { return Thor.tr(s, Thor.language + Thor.revision) }
    signal languageChosen(string code)
    // po zmianie ustawień zapisanych w gui.json
    signal settingsChanged()

    property bool trayAvailable: false
    property var updater: null

    contentWidth: availableWidth
    clip: true

    // Lista języków z plików qml/lang/Lang_<kod>.qml (nazwy w danym języku).
    // Polski i angielski na początku, pozostałe alfabetycznie.
    readonly property var languages: {
        const out = []
        for (const code of JSON.parse(Thor.languages_json())) {
            const comp = Qt.createComponent("lang/Lang_" + code + ".qml")
            if (comp.status !== Component.Ready) continue
            const obj = comp.createObject(page)
            out.push({ code: code, name: obj.name })
            obj.destroy()
        }
        const first = ["pl", "en"]
        out.sort((a, b) => {
            const ia = first.indexOf(a.code), ib = first.indexOf(b.code)
            if (ia >= 0 || ib >= 0) return (ia < 0 ? 99 : ia) - (ib < 0 ? 99 : ib)
            return a.name.localeCompare(b.name)
        })
        return out
    }

    readonly property var profileNames: JSON.parse(Thor.profiles_json(Thor.language + Thor.revision + "|" + Thor.profiles_revision)).map(p => p.name)

    function setBool(key, value) {
        Thor.set_setting_bool(key, value)
        page.settingsChanged()
    }

    ColumnLayout {
        width: page.availableWidth
        spacing: 10

        GroupBox {
            title: t("Język aplikacji")
            Layout.fillWidth: true
            GridLayout {
                anchors.fill: parent
                columns: 2
                columnSpacing: 16
                Label { text: t("Język") + ":" }
                ComboBox {
                    id: lang
                    Layout.fillWidth: true
                    textRole: "name"
                    valueRole: "code"
                    model: page.languages
                    function sync() { currentIndex = indexOfValue(Thor.language) }
                    onModelChanged: sync()
                    Component.onCompleted: sync()
                    Connections { target: Thor; function onLanguageChanged() { lang.sync() } }
                    onActivated: page.languageChosen(currentValue)
                }
                Item { width: 1; height: 1 }
                Label {
                    text: t("Zmiana języka jest zapisywana i stosowana od razu.")
                    opacity: 0.6
                    font.pointSize: 9
                }
            }
        }

        GroupBox {
            title: t("Zasobnik systemowy i autostart")
            Layout.fillWidth: true
            ColumnLayout {
                anchors.fill: parent
                spacing: 2
                CheckBox {
                    id: trayBox
                    text: t("Pokazuj ikonę w zasobniku systemowym")
                    enabled: page.trayAvailable
                    checked: Thor.setting_bool("tray", true)
                    onToggled: page.setBool("tray", checked)
                }
                CheckBox {
                    text: t("Zamknięcie okna chowa program do zasobnika")
                    leftPadding: 28
                    enabled: page.trayAvailable && trayBox.checked
                    checked: Thor.setting_bool("close_to_tray", true)
                    onToggled: page.setBool("close_to_tray", checked)
                }
                CheckBox {
                    id: autostartBox
                    text: page.trayAvailable ? t("Uruchamiaj razem z systemem (w zasobniku)") : t("Uruchamiaj razem z systemem")
                    checked: Thor.autostart_enabled()
                    onToggled: {
                        const err = Thor.set_autostart(checked)
                        if (err) {
                            autostartError.text = err
                            checked = Thor.autostart_enabled()
                        } else {
                            autostartError.text = ""
                        }
                    }
                }
                Label {
                    id: autostartError
                    visible: text.length > 0
                    color: "#d04040"
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                }
                RowLayout {
                    spacing: 8
                    CheckBox {
                        id: restoreBox
                        text: t("Po podłączeniu klawiatury zastosuj profil:")
                        checked: Thor.setting_bool("restore_on_connect", false)
                        onToggled: page.setBool("restore_on_connect", checked)
                    }
                    ComboBox {
                        id: connectProfile
                        enabled: restoreBox.checked
                        Layout.preferredWidth: 240
                        // pierwsza pozycja = ostatnio używany
                        model: [t("ostatnio używany")].concat(page.profileNames)
                        function sync() {
                            const name = Thor.setting_str("connect_profile")
                            const i = page.profileNames.indexOf(name)
                            currentIndex = i >= 0 ? i + 1 : 0
                        }
                        onModelChanged: sync()
                        Component.onCompleted: sync()
                        onActivated: (index) => {
                            Thor.set_setting_str("connect_profile", index === 0 ? "" : page.profileNames[index - 1])
                            page.settingsChanged()
                        }
                    }
                }
                Label {
                    text: page.trayAvailable
                          ? t("Profil jest stosowany także przy starcie programu, jeśli klawiatura jest już podłączona. Działa, dopóki program jest uruchomiony (np. w zasobniku).")
                          : t("Zasobnik systemowy jest niedostępny w tym środowisku – program działa tylko z otwartym oknem.")
                    opacity: 0.6
                    font.pointSize: 9
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                }
            }
        }

        GroupBox {
            title: t("Aktualizacje")
            Layout.fillWidth: true
            ColumnLayout {
                anchors.fill: parent
                spacing: 4
                CheckBox {
                    text: t("Sprawdzaj przy starcie, czy jest nowa wersja (najwyżej raz dziennie)")
                    checked: Thor.setting_bool("check_updates", true)
                    onToggled: Thor.set_setting_bool("check_updates", checked)
                }
                RowLayout {
                    spacing: 10
                    Button {
                        text: t("Sprawdź teraz")
                        enabled: page.updater && !page.updater.checking
                        onClicked: page.updater.check(true)
                    }
                    BusyIndicator {
                        running: page.updater && page.updater.checking
                        visible: running
                        Layout.preferredHeight: 28
                        Layout.preferredWidth: 28
                    }
                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        text: {
                            if (!page.updater) return ""
                            switch (page.updater.lastResult) {
                            case "uptodate": return t("Masz najnowszą wersję ({v}).").replace("{v}", "V" + Thor.version())
                            case "available": return t("Dostępna jest nowa wersja: {v}.").replace("{v}", page.updater.latestTag)
                            case "error": return t("Nie udało się sprawdzić aktualizacji.") + (page.updater.lastError ? " (" + page.updater.lastError + ")" : "")
                            default: return t("Bieżąca wersja: {v}").replace("{v}", "V" + Thor.version())
                            }
                        }
                    }
                    Button {
                        visible: page.updater && page.updater.lastResult === "available"
                        text: t("Pobierz")
                        onClicked: Qt.openUrlExternally(page.updater.latestUrl)
                    }
                }
                Label {
                    text: t("Program pyta tylko serwer GitHub o numer najnowszego wydania – nie wysyła żadnych danych o Tobie ani o klawiaturze.")
                    opacity: 0.6
                    font.pointSize: 9
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                }
            }
        }

        Item { Layout.fillHeight: true }
    }
}
