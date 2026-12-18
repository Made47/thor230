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

    // ---- historia (cofnij / ponów)
    // Zapamiętujemy stan sprzed zmiany dopiero, gdy kolory naprawdę się zmienią
    // (pociągnięcie pędzla po wielu klawiszach = jeden krok).
    readonly property int historyLimit: 100
    property var undoStack: []
    property var redoStack: []
    property var pending: null
    property bool restoring: false

    function beginChange() { pending = kb.colors }

    function setColors(c) {
        beginChange()
        kb.colors = c
    }

    function undo() {
        if (undoStack.length === 0) return
        restoring = true
        redoStack = redoStack.concat([kb.colors])
        kb.colors = undoStack[undoStack.length - 1]
        undoStack = undoStack.slice(0, -1)
        restoring = false
    }

    function redo() {
        if (redoStack.length === 0) return
        restoring = true
        undoStack = undoStack.concat([kb.colors])
        kb.colors = redoStack[redoStack.length - 1]
        redoStack = redoStack.slice(0, -1)
        restoring = false
    }

    function resetHistory() {
        undoStack = []
        redoStack = []
        pending = null
    }

    function stripped() {
        // do zapisu: "#rrggbb" -> "rrggbb", bez zgaszonych klawiszy
        const out = {}
        for (const n in kb.colors) {
            const v = kb.colors[n].replace("#", "").toLowerCase()
            if (v !== "000000") out[n] = v
        }
        return out
    }

    function parsed(obj) {
        const c = {}
        for (const n in obj) c[n] = "#" + String(obj[n]).replace("#", "").toLowerCase()
        return c
    }

    Label {
        text: t("Lewy przycisk: użyj narzędzia (pędzel maluje także przeciąganiem). Prawy przycisk: pobierz kolor z klawisza. Ctrl+Z cofa, Ctrl+Y ponawia. „Zastosuj” wysyła kolory i włącza tryb Własny.")
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }

    // narzędzia
    RowLayout {
        spacing: 4
        ButtonGroup { id: tools }
        Repeater {
            model: [
                { id: "brush", label: "Pędzel" },
                { id: "rect", label: "Prostokąt" },
                { id: "gradient", label: "Gradient" },
                { id: "replace", label: "Zamień kolor" }
            ]
            Button {
                required property var modelData
                text: t(modelData.label)
                checkable: true
                checked: kb.tool === modelData.id
                ButtonGroup.group: tools
                onClicked: kb.tool = modelData.id
                ToolTip.visible: hovered
                ToolTip.delay: 600
                ToolTip.text: ({
                    brush: t("Maluj klawisze kliknięciem lub przeciąganiem."),
                    rect: t("Przeciągnij prostokąt – klawisze w środku dostaną kolor pędzla."),
                    gradient: t("Przeciągnij linię – przejście od koloru pędzla do drugiego koloru."),
                    replace: t("Kliknij klawisz – jego kolor zmieni się na kolor pędzla na całej klawiaturze.")
                })[modelData.id]
            }
        }
        Item { width: 12 }
        Label { text: t("Kolor 2") + ":"; visible: kb.tool === "gradient" }
        Rectangle {
            visible: kb.tool === "gradient"
            width: 44; height: 28; radius: 4
            color: kb.brush2
            border.color: "#666"
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: brush2Dialog.open() }
        }
        ToolButton {
            visible: kb.tool === "gradient"
            text: "⇄"
            ToolTip.visible: hovered
            ToolTip.text: t("Zamień kolory")
            onClicked: { const b = kb.brush; kb.brush = kb.brush2; kb.brush2 = b }
        }
        Item { Layout.fillWidth: true }
        Button { text: t("Cofnij"); enabled: page.undoStack.length > 0; onClicked: page.undo() }
        Button { text: t("Ponów"); enabled: page.redoStack.length > 0; onClicked: page.redo() }
    }

    KeyboardView {
        id: kb
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.minimumHeight: 220
        onBrushPicked: (c) => brush = c
        onStrokeStarted: page.beginChange()
        onColorsChanged: {
            if (page.restoring || page.pending === null) return
            if (page.pending !== colors) {
                page.undoStack = page.undoStack.concat([page.pending]).slice(-page.historyLimit)
                page.redoStack = []
            }
            page.pending = null
        }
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
                const c = kb.copyColors()
                for (const k of page.groups[group.currentText]) c[k] = kb.hex(kb.brush)
                page.setColors(c)
            }
        }
        Item { Layout.fillWidth: true }
    }

    RowLayout {
        Layout.fillWidth: true
        Button { text: t("Wyczyść"); onClicked: page.setColors({}) }
        Button { text: t("Wczytaj…"); onClicked: { fileDialog.saving = false; fileDialog.open() } }
        Button { text: t("Zapisz…"); onClicked: { fileDialog.saving = true; fileDialog.open() } }
        Item { Layout.fillWidth: true }
        Button {
            text: t("Zastosuj")
            highlighted: true
            onClicked: page.error(Thor.apply_perkey(JSON.stringify(page.stripped())))
        }
    }

    // skróty działają tylko na tej zakładce
    Shortcut { sequences: [StandardKey.Undo]; enabled: page.visible; onActivated: page.undo() }
    Shortcut { sequences: [StandardKey.Redo, "Ctrl+Y"]; enabled: page.visible; onActivated: page.redo() }

    ColorDialog {
        id: brushDialog
        title: t("Pędzel")
        selectedColor: kb.brush
        onAccepted: kb.brush = selectedColor
    }

    ColorDialog {
        id: brush2Dialog
        title: t("Kolor 2")
        selectedColor: kb.brush2
        onAccepted: kb.brush2 = selectedColor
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
                else page.setColors(page.parsed(r.data))
            }
        }
    }

    // profil z kolorami klawiszy zastosowany spoza tej zakładki (np. z zasobnika)
    Connections {
        target: Thor
        function onPerkey_revisionChanged() { page.setColors(page.parsed(JSON.parse(Thor.perkey_state()))) }
    }

    Component.onCompleted: kb.colors = parsed(JSON.parse(Thor.perkey_state()))
}
