import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import pl.thor230

ApplicationWindow {
    function t(s) { return Thor.tr(s, Thor.language + Thor.revision) }

    id: win
    width: 980
    height: 640
    minimumWidth: 820
    minimumHeight: 460
    // okno pokazuje Component.onCompleted (przy --minimized zostaje w zasobniku)
    visible: false
    title: t("Thor 230 TKL Wireless – podświetlenie")

    // Ustawiane z cpp/app.cpp przed utworzeniem okna.
    property bool startHidden: false
    property bool trayAvailable: false

    // Ustawienia (gui.json), odświeżane przez reloadSettings().
    property bool trayPref: true
    property bool closeToTray: true
    property bool restoreOnConnect: false
    property string connectProfile: ""
    // Czyta cpp/app.cpp: pokazuje/ukrywa ikonę w zasobniku.
    readonly property bool trayEnabled: trayAvailable && trayPref
    // Komunikat w dymku ikony w zasobniku (cpp/app.cpp).
    signal trayMessage(string title, string text)

    function reloadSettings() {
        trayPref = Thor.setting_bool("tray", true)
        closeToTray = Thor.setting_bool("close_to_tray", true)
        restoreOnConnect = Thor.setting_bool("restore_on_connect", false)
        connectProfile = Thor.setting_str("connect_profile")
    }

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

    // ---- zasobnik (wywoływane z cpp/app.cpp)

    function showWindow() {
        win.show()
        win.raise()
        win.requestActivate()
    }

    function toggleWindow() {
        if (win.visible && win.active) win.hide()
        else showWindow()
    }

    function applyProfile(name) {
        const err = Thor.apply_profile(name)
        if (err) {
            showWindow()
            showError(err)
        } else if (!win.visible) {
            trayMessage(t("Zastosowano profil"), name)
        }
    }

    function applyOff() {
        const err = Thor.apply_effect(0, 0, 0, "#000000", false)
        if (err) {
            showWindow()
            showError(err)
        }
    }

    function trayMenu() {
        const list = JSON.parse(Thor.profiles_json(Thor.language + Thor.profiles_revision))
        return {
            tooltip: "Thor 230" + (Thor.active_profile ? " – " + Thor.active_profile : ""),
            show: t("Pokaż okno"),
            profilesTitle: t("Profile"),
            noProfiles: t("Brak profili"),
            off: t("Wyłącz podświetlenie"),
            quit: t("Zakończ"),
            profiles: list.map(p => ({ name: p.name, active: p.active }))
        }
    }

    onClosing: (close) => {
        if (trayEnabled && closeToTray) {
            close.accepted = false
            win.hide()
            if (!Thor.setting_bool("tray_hint_shown", false)) {
                Thor.set_setting_bool("tray_hint_shown", true)
                trayMessage("Thor 230", t("Program działa dalej w zasobniku. Kliknij ikonę, aby otworzyć okno; „Zakończ” w jej menu zamyka program."))
            }
        } else {
            Qt.quit()
        }
    }

    UpdateChecker { id: updater }

    Rectangle {
        id: root
        anchors.fill: parent
        color: win.palette.window

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // Baner nowej wersji
        Rectangle {
            Layout.fillWidth: true
            visible: updater.available && !updater.dismissed
            implicitHeight: bannerRow.implicitHeight + 12
            color: Qt.rgba(win.palette.highlight.r, win.palette.highlight.g, win.palette.highlight.b, 0.18)
            RowLayout {
                id: bannerRow
                anchors.fill: parent
                anchors.leftMargin: 12
                anchors.rightMargin: 8
                spacing: 8
                Label {
                    Layout.fillWidth: true
                    text: t("Dostępna jest nowa wersja: {v}.").replace("{v}", updater.latestTag)
                    wrapMode: Text.WordWrap
                }
                Button { text: t("Pobierz"); highlighted: true; onClicked: Qt.openUrlExternally(updater.latestUrl) }
                Button { text: t("Pomiń tę wersję"); onClicked: updater.skip() }
                ToolButton { text: "✕"; onClicked: updater.dismissed = true }
            }
        }

        TabBar {
            id: tabs
            Layout.fillWidth: true
            TabButton { text: t("Efekt") }
            TabButton { text: t("Własny (per-key)") }
            TabButton { text: t("Klawisze") }
            TabButton { text: t("Profile") }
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
            KeysPage { onError: (msg) => win.showError(msg) }
            ProfilesPage { onError: (msg) => win.showError(msg) }
            InfoPage { onError: (msg) => win.showError(msg) }
            SettingsPage {
                trayAvailable: win.trayAvailable
                updater: updater
                onLanguageChosen: (code) => win.loadLanguage(code)
                onSettingsChanged: win.reloadSettings()
            }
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

    // Po podłączeniu klawiatury (i przy starcie, jeśli jest podłączona) - wybrany profil.
    Timer {
        interval: 3000
        repeat: true
        triggeredOnStart: true
        running: win.restoreOnConnect
        onTriggered: {
            if (!Thor.poll_connection()) return
            const name = win.connectProfile || Thor.active_profile
            if (!name || !Thor.profile_exists(name)) return
            const err = Thor.apply_profile(name)
            if (!err) win.trayMessage(t("Zastosowano profil"), name)
            else if (win.visible) win.showError(err)
        }
    }

    Component.onCompleted: {
        reloadSettings()
        loadLanguage(Thor.language)
        const err = Thor.read_state()
        if (!startHidden) {
            win.show()
            showError(err)
        }
        updater.checkIfDue()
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
                if (t === tabs.count - 1) Qt.quit()
                else { shot.tab = t + 1; tabs.currentIndex = t + 1; shot.start() }
            })
        }
    }
}
