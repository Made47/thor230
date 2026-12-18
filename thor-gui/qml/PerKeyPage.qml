import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
import pl.thor230

ColumnLayout {
    function t(s) { return Thor.tr(s, Thor.language + Thor.revision) }

    id: page
    signal error(string msg)
    spacing: 8

    readonly property var groups: JSON.parse(Thor.groups_json())
    readonly property var swatches: ["#ff0000", "#ff8000", "#ffff00", "#00ff00", "#00ffff", "#0080ff", "#0000ff", "#ff00ff", "#ffffff", "#000000"]

    function stripped() {
        // do zapisu: "#rrggbb" -> "rrggbb", bez zgaszonych klawiszy
        const out = {}
        for (const n in kb.colors) {
            const v = kb.colors[n].replace("#", "").toLowerCase()
            if (v !== "000000") out[n] = v
        }
        return out
    }

    function loadColors(obj) {
        const c = {}
        for (const n in obj) c[n] = "#" + String(obj[n]).replace("#", "")
        kb.colors = c
    }

    Label {
        text: t("Lewy przycisk (także przeciąganie): maluj klawisze. Prawy przycisk: pobierz kolor z klawisza. „Zastosuj” wysyła kolory i włącza tryb Własny.")
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }

    KeyboardView {
        id: kb
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.minimumHeight: 240
        onBrushPicked: (c) => brush = c
    }

    RowLayout {
        spacing: 6
        Label { text: t("Pędzel") + ":" }
        Rectangle {
            width: 60; height: 28; radius: 4
            color: kb.brush
            border.color: "#666"
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: brushDialog.open() }
        }
        Repeater {
            model: page.swatches
            ColorSwatch { color: modelData; onPicked: (c) => kb.brush = c }
        }
        Item { width: 12 }
        ComboBox { id: group; model: Object.keys(page.groups) }
        Button {
            text: t("Maluj grupę")
            onClicked: {
                const c = {}
                for (const n in kb.colors) c[n] = kb.colors[n]
                for (const k of page.groups[group.currentText]) c[k] = kb.brush.toString()
                kb.colors = c
            }
        }
        Item { Layout.fillWidth: true }
    }

    RowLayout {
        Layout.fillWidth: true
        Button { text: t("Wyczyść"); onClicked: kb.colors = ({}) }
        Button { text: t("Wczytaj…"); onClicked: { fileDialog.saving = false; fileDialog.open() } }
        Button { text: t("Zapisz…"); onClicked: { fileDialog.saving = true; fileDialog.open() } }
        Item { Layout.fillWidth: true }
        Button {
            text: t("Zastosuj")
            highlighted: true
            onClicked: page.error(Thor.apply_perkey(JSON.stringify(page.stripped())))
        }
    }

    ColorDialog {
        id: brushDialog
        title: t("Pędzel")
        selectedColor: kb.brush
        onAccepted: kb.brush = selectedColor
    }

    FileDialog {
        id: fileDialog
        property bool saving: false
        title: saving ? t("Zapisz układ") : t("Wczytaj układ")
        fileMode: saving ? FileDialog.SaveFile : FileDialog.OpenFile
        nameFilters: ["JSON (*.json)"]
        currentFolder: Thor.config_dir_url()
        onAccepted: {
            if (saving) {
                page.error(Thor.save_preset(selectedFile, JSON.stringify(page.stripped())))
            } else {
                const r = JSON.parse(Thor.load_preset(selectedFile))
                if (r.error) page.error(r.error)
                else page.loadColors(r.data)
            }
        }
    }

    Component.onCompleted: loadColors(JSON.parse(Thor.perkey_state()))
}
