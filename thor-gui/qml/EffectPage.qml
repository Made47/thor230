import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
import pl.thor230

ColumnLayout {
    function t(s) { return Thor.tr(s, Thor.language + Thor.revision) }

    id: page
    signal error(string msg)
    spacing: 10

    readonly property var effects: JSON.parse(Thor.effects_json())
    // wybrany efekt pamiętany po numerze - lista nazw przebudowuje się przy zmianie języka
    property int selectedId: Thor.effect
    readonly property var current: effects[Math.max(0, indexOfEffect(selectedId))]
    readonly property bool hasParams: current.params
    readonly property bool hasSpeed: current.params && current.speed
    readonly property bool hasColor: current.params && current.color
    property color chosen: Thor.color
    readonly property var swatches: ["#ff0000", "#ff8000", "#ffff00", "#00ff00", "#00ffff", "#0080ff", "#0000ff", "#ff00ff", "#ffffff"]

    function indexOfEffect(id) {
        for (let i = 0; i < effects.length; ++i)
            if (effects[i].id === id) return i
        return -1
    }

    // stan odczytany z klawiatury -> kontrolki
    Connections {
        target: Thor
        function onEffectChanged() { page.selectedId = Thor.effect }
        function onBrightnessChanged() { bright.value = Thor.brightness }
        function onSpeedChanged() { speed.value = Thor.speed }
        function onMulticolorChanged() { multi.checked = Thor.multicolor }
        function onColorChanged() { page.chosen = Thor.color }
    }

    Label {
        text: Thor.status.length > 0 ? Thor.status : t("Stan: nie odczytano")
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }

    GroupBox {
        title: t("Efekt")
        Layout.fillWidth: true

        GridLayout {
            anchors.fill: parent
            columns: 2
            columnSpacing: 16
            rowSpacing: 10

            Label { text: t("Efekt") + ":" }
            ComboBox {
                id: combo
                Layout.fillWidth: true
                model: page.effects.map(e => Thor.effect_name(e.id, Thor.language + Thor.revision))
                currentIndex: Math.max(0, page.indexOfEffect(page.selectedId))
                onModelChanged: currentIndex = Math.max(0, page.indexOfEffect(page.selectedId))
                onActivated: (index) => {
                    page.selectedId = page.effects[index].id
                    const c = Thor.effect_color(page.selectedId)
                    if (c.length > 0) page.chosen = c
                }
            }

            Label { text: t("Natężenie") + ":"; enabled: page.hasParams }
            RowLayout {
                enabled: page.hasParams
                Slider { id: bright; from: 0; to: 4; stepSize: 1; snapMode: Slider.SnapAlways; value: Thor.brightness; Layout.fillWidth: true }
                Label { text: bright.value.toFixed(0); Layout.preferredWidth: 16 }
            }

            Label { text: t("Prędkość") + ":"; enabled: page.hasSpeed }
            RowLayout {
                enabled: page.hasSpeed
                Slider { id: speed; from: 0; to: 4; stepSize: 1; snapMode: Slider.SnapAlways; value: Thor.speed; Layout.fillWidth: true }
                Label { text: speed.value.toFixed(0); Layout.preferredWidth: 16 }
            }

            Label { text: t("Kolor") + ":"; enabled: page.hasColor }
            RowLayout {
                enabled: page.hasColor && !multi.checked
                spacing: 6
                Rectangle {
                    width: 60; height: 28; radius: 4
                    color: page.chosen
                    border.color: "#666"
                    opacity: parent.enabled ? 1 : 0.35
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: colorDialog.open() }
                }
                Repeater {
                    model: page.swatches
                    ColorSwatch { color: modelData; onPicked: (c) => page.chosen = c }
                }
                Item { Layout.fillWidth: true }
            }

            Item { width: 1; height: 1 }
            CheckBox { id: multi; text: t("Wielokolorowy"); enabled: page.hasColor; checked: Thor.multicolor }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        Button {
            text: t("Odczytaj z klawiatury")
            onClicked: page.error(Thor.read_state())
        }
        Item { Layout.fillWidth: true }
        Button {
            text: t("Zastosuj")
            highlighted: true
            onClicked: page.error(Thor.apply_effect(page.current.id, bright.value, speed.value,
                                                    page.chosen.toString(), multi.checked))
        }
    }

    Label {
        text: t("Kolory innych efektów ustawione wcześniej w programie Genesis mogą wrócić do domyślnych przy pierwszej zmianie koloru z tego panelu.")
        wrapMode: Text.WordWrap
        opacity: 0.6
        font.pointSize: 9
        Layout.fillWidth: true
    }

    Item { Layout.fillHeight: true }

    ColorDialog {
        id: colorDialog
        title: t("Wybierz kolor")
        selectedColor: page.chosen
        onAccepted: page.chosen = selectedColor
    }
}
