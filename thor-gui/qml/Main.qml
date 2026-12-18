import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import pl.thor230

ApplicationWindow {
    function t(s) { return Thor.tr(s, Thor.language + Thor.revision) }

    id: win
    width: 980
    height: 520
    minimumWidth: 820
    minimumHeight: 440
    visible: true
    title: t("Thor 230 TKL Wireless – podświetlenie")

    // Wczytuje plik qml/lang/Lang_<kod>.qml i przekazuje słownik do Rusta.
    // Teksty, których brakuje w pliku, są brane z angielskiego (poza polskim - to język źródłowy).
    function langObject(code) {
        const comp = Qt.createComponent("lang/Lang_" + code + ".qml")
        if (comp.status !== Component.Ready) {
            console.warn("Brak pliku języka", code, comp.errorString())
            return null
        }
        return comp.createObject(win)
    }

    function loadLanguage(code) {
        const lang = langObject(code)
        if (!lang) {
            if (code !== "en") loadLanguage("en")
            return
        }
        let strings = {}
        let effects = {}
        if (code !== "pl") {
            const fallback = langObject("en")
            if (fallback) {
                Object.assign(strings, fallback.strings)
                Object.assign(effects, fallback.effects)
                fallback.destroy()
            }
        }
        Object.assign(strings, lang.strings)
        Object.assign(effects, lang.effects)
        lang.destroy()
        Thor.set_app_language(code, JSON.stringify(strings), JSON.stringify(effects))
    }

    function showError(msg) {
        if (msg && msg.length > 0) {
            errorText.text = msg
            errorDialog.open()
            return true
        }
        return false
    }

    Rectangle {
        id: root
        anchors.fill: parent
        color: win.palette.window

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        TabBar {
            id: tabs
            Layout.fillWidth: true
            TabButton { text: t("Efekt") }
            TabButton { text: t("Własny (per-key)") }
            TabButton { text: t("Informacje o urządzeniu") }
            TabButton { text: t("Ustawienia") }
        }

        StackLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.margins: 12
            currentIndex: tabs.currentIndex
            EffectPage { onError: (msg) => win.showError(msg) }
            PerKeyPage { onError: (msg) => win.showError(msg) }
            InfoPage { }
            SettingsPage { onLanguageChosen: (code) => win.loadLanguage(code) }
        }
    }
    }

    Dialog {
        id: errorDialog
        anchors.centerIn: parent
        modal: true
        title: t("Błąd")
        standardButtons: Dialog.Ok
        width: Math.min(win.width - 60, 640)
        Label {
            id: errorText
            width: parent.width
            wrapMode: Text.WordWrap
            textFormat: Text.PlainText
        }
    }

    Component.onCompleted: {
        loadLanguage(Thor.language)
        showError(Thor.read_state())
    }

    // Tryb testowy (THOR230_SCREENSHOT): zrzut każdej zakładki do pliku i wyjście.
    Timer {
        id: shot
        property int tab: 0
        readonly property string base: Thor.screenshot_path()
        interval: 500
        running: base.length > 0
        onTriggered: {
            const t = tab
            root.grabToImage(r => {
                r.saveToFile(shot.base + "-" + t + ".png")
                if (t === 3) Qt.quit()
                else { shot.tab = t + 1; tabs.currentIndex = t + 1; shot.start() }
            })
        }
    }
}
