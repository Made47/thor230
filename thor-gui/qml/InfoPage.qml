import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import pl.thor230

ScrollView {
    function t(s) { return Thor.tr(s, Thor.language + Thor.revision) }

    id: page
    signal error(string msg)
    contentWidth: availableWidth
    clip: true
    property var devices: JSON.parse(Thor.device_info_json())
    property var hw: JSON.parse(Thor.hw_json())

    function refresh() {
        devices = JSON.parse(Thor.device_info_json())
        hw = JSON.parse(Thor.hw_json())
        hwBox.load()
    }

    // po zmianach z innych zakładek (np. przywrócenie ustawień)
    Connections { target: Thor; function onRemap_revisionChanged() { page.refresh() } }

    ColumnLayout {
    width: page.availableWidth
    spacing: 10

    function usbText(d) {
        return d.speed + " Mb/s, " + t("magistrala") + " " + d.bus + " " + t("urządzenie") + " " + d.devnum
    }

    Label {
        visible: page.devices.length === 0
        text: t("Nie znaleziono klawiatury Thor 230 (ani odbiornika, ani kabla).")
    }

    Repeater {
        model: page.devices
        GroupBox {
            required property var modelData
            Layout.fillWidth: true
            title: modelData.cable ? t("Klawiatura (kabel USB)") : t("Odbiornik 2.4 GHz")
            GridLayout {
                columns: 2
                columnSpacing: 24
                Label { text: t("Model"); font.bold: true }
                Label { text: modelData.model }
                Label { text: t("Wersja firmware"); font.bold: true }
                Label { text: modelData.firmware + " (" + (modelData.cable ? "USB" : t("odbiornik 2.4G")) + ")" }
                Label { text: t("Producent układu"); font.bold: true }
                Label { text: modelData.vendor }
                Label { text: "VID:PID"; font.bold: true }
                Label { text: modelData.vidpid }
                Label { text: "USB"; font.bold: true; visible: modelData.bus !== "" }
                Label { text: page.usbText(modelData); visible: modelData.bus !== "" }
            }
        }
    }

    GroupBox {
        id: hwBox
        Layout.fillWidth: true
        title: t("Ustawienia klawiatury")
        visible: page.devices.some(d => d.cable) || !page.hw.error

        function load() {
            if (page.hw.error) return
            debounce.value = page.hw.debounce
            dkOn.checked = page.hw.double_key > 0
            dkSlider.value = page.hw.double_key > 0 ? page.hw.double_key : 10
            sleepOn.checked = page.hw.sleep > 0
            const i = page.hw.steps.indexOf(page.hw.sleep)
            sleepSlider.value = i >= 0 ? i : page.hw.steps.indexOf(120)
        }

        function sleepText(sec) {
            return sec % 60 === 0 ? (sec / 60) + " min" : (sec < 60 ? sec + " s" : (sec / 60).toLocaleString(Qt.locale(), "f", 1) + " min")
        }

        Component.onCompleted: load()

        GridLayout {
            anchors.fill: parent
            columns: 3
            columnSpacing: 16
            Label { text: t("Uśpienie"); font.bold: true }
            RowLayout {
                Layout.fillWidth: true
                Switch { id: sleepOn; text: checked ? "ON" : "OFF" }
                Slider {
                    id: sleepSlider
                    Layout.fillWidth: true
                    enabled: sleepOn.checked
                    from: 0; to: page.hw.steps.length - 1; stepSize: 1; snapMode: Slider.SnapAlways
                }
            }
            Label {
                Layout.preferredWidth: 70
                text: sleepOn.checked ? hwBox.sleepText(page.hw.steps[sleepSlider.value]) : t("wyłączone")
            }
            Item { width: 1; height: 1 }
            Label {
                Layout.columnSpan: 2
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                opacity: 0.6
                font.pointSize: 9
                text: t("W trybie bezprzewodowym klawiatura usypia się po tym czasie bezczynności.")
            }
            Label { text: "Debounce"; font.bold: true }
            Slider { id: debounce; Layout.fillWidth: true; from: 1; to: 5; stepSize: 1; snapMode: Slider.SnapAlways; value: 2 }
            Label { text: "Stage " + debounce.value }
            Item { width: 1; height: 1 }
            Label {
                Layout.columnSpan: 2
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                opacity: 0.6
                font.pointSize: 9
                text: t("Czas na ustabilizowanie styku: wyżej = mniej przypadkowych podwójnych znaków, niżej = minimalnie szybsza reakcja.")
            }
            Label { text: t("Podwójny klawisz"); font.bold: true }
            RowLayout {
                Layout.fillWidth: true
                Switch { id: dkOn; text: checked ? "ON" : "OFF" }
                Slider {
                    id: dkSlider
                    Layout.fillWidth: true
                    enabled: dkOn.checked
                    from: 10; to: 127; stepSize: 1; snapMode: Slider.SnapAlways; value: 10
                }
            }
            Label { text: dkOn.checked ? dkSlider.value + " ms" : t("wyłączone") }
            Item { width: 1; height: 1 }
            Label {
                Layout.columnSpan: 2
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                opacity: 0.6
                font.pointSize: 9
                text: t("Ignoruje ponowne wciśnięcie tego samego klawisza w tym czasie – pomaga, gdy przełącznik „dubluje” litery.")
            }
            RowLayout {
                Layout.columnSpan: 3
                Layout.fillWidth: true
                Label {
                    visible: !!page.hw.error
                    text: page.hw.error || ""
                    color: "#d04040"
                    wrapMode: Text.WordWrap
                    Layout.fillWidth: true
                }
                Item { Layout.fillWidth: true; visible: !page.hw.error }
                Button {
                    text: t("Przywróć ustawienia fabryczne…")
                    onClicked: resetDialog.open()
                }
                Button {
                    text: t("Zastosuj")
                    highlighted: true
                    enabled: !page.hw.error
                    onClicked: {
                        const err = Thor.apply_hw(debounce.value, sleepOn.checked ? page.hw.steps[sleepSlider.value] : 0, dkOn.checked ? dkSlider.value : 0)
                        page.error(err)
                        if (!err) page.refresh()
                    }
                }
            }
        }
    }

    GroupBox {
        Layout.fillWidth: true
        title: t("Oprogramowanie")
        GridLayout {
            columns: 2
            columnSpacing: 24
            Label { text: t("Wersja oprogramowania"); font.bold: true }
            Label { text: "V" + Thor.version() + " (thorctl / thor-gui, Rust + Qt)" }
        }
    }

    Item { Layout.fillHeight: true }

    RowLayout {
        Item { Layout.fillWidth: true }
        Button { text: t("Odśwież"); onClicked: page.refresh() }
    }
    }

    Dialog {
        id: resetDialog
        anchors.centerIn: Overlay.overlay
        modal: true
        width: 460
        title: t("Przywrócić ustawienia fabryczne?")
        standardButtons: Dialog.Yes | Dialog.No
        Label {
            width: parent.width
            wrapMode: Text.WordWrap
            text: t("Klawiatura wróci do stanu fabrycznego: podświetlenie i kolory efektów, przemapowanie klawiszy, makro, uśpienie, debounce i podwójny klawisz. Twoje profile w programie zostaną.")
        }
        onAccepted: {
            const err = Thor.factory_reset()
            page.error(err)
            page.refresh()
        }
    }
}
