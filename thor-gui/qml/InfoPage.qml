import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import pl.thor230

ColumnLayout {
    function t(s) { return Thor.tr(s, Thor.language + Thor.revision) }

    id: page
    spacing: 10
    property var devices: JSON.parse(Thor.device_info_json())

    function refresh() { devices = JSON.parse(Thor.device_info_json()) }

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
            title: modelData.cable ? t("Klawiatura (kabel USB)") : t("Odbiornik 2.4 GHz (sterowanie nieobsługiwane)")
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
