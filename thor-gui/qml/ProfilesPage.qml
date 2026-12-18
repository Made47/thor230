import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import pl.thor230

// Profile: nazwane zestawy ustawień (efekt, natężenie, prędkość, kolor, kolory klawiszy).
ColumnLayout {
    function t(s) { return Thor.tr(s, Thor.language + Thor.revision) }

    id: page
    signal error(string msg)
    spacing: 8

    readonly property var profiles: JSON.parse(Thor.profiles_json(Thor.language + Thor.revision + "|" + Thor.profiles_revision + "|" + Thor.active_profile))
    property string selected: ""
    readonly property bool hasSelection: profiles.some(p => p.name === selected)

    onProfilesChanged: {
        if (!hasSelection) {
            const a = profiles.find(p => p.active)
            selected = a ? a.name : (profiles.length > 0 ? profiles[0].name : "")
        }
    }

    function apply(name) {
        page.error(Thor.apply_profile(name))
    }

    Label {
        text: t("Profil zapamiętuje efekt z jego ustawieniami albo kolory wszystkich klawiszy (tryb Własny). Zapisz bieżący stan klawiatury i przełączaj się jednym kliknięciem – także z ikony w zasobniku.")
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }

    Frame {
        Layout.fillWidth: true
        Layout.fillHeight: true
        padding: 1

        ListView {
            id: list
            anchors.fill: parent
            clip: true
            model: page.profiles
            ScrollBar.vertical: ScrollBar { }
            delegate: ItemDelegate {
                required property var modelData
                width: ListView.view.width
                highlighted: modelData.name === page.selected
                onClicked: page.selected = modelData.name
                onDoubleClicked: page.apply(modelData.name)
                contentItem: RowLayout {
                    spacing: 10
                    Rectangle {
                        width: 14; height: 14; radius: 7
                        color: modelData.color || "transparent"
                        border.color: modelData.color ? "#666" : "transparent"
                    }
                    ColumnLayout {
                        spacing: 0
                        Layout.fillWidth: true
                        Label {
                            text: modelData.name + (modelData.active ? "   ✓ " + t("aktywny") : "")
                            font.bold: true
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                        Label {
                            text: modelData.description
                            opacity: 0.7
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }
                }
            }

            Label {
                anchors.centerIn: parent
                width: parent.width - 40
                visible: page.profiles.length === 0
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
                opacity: 0.6
                text: t("Brak profili. Ustaw podświetlenie na zakładce Efekt albo Własny, a potem kliknij „Zapisz bieżący jako…”.")
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        Button {
            text: t("Zapisz bieżący jako…")
            onClicked: { nameDialog.renaming = false; nameField.text = page.hasSelection && Thor.active_profile === page.selected ? page.selected : ""; nameDialog.open() }
        }
        Button {
            text: t("Zmień nazwę…")
            enabled: page.hasSelection
            onClicked: { nameDialog.renaming = true; nameField.text = page.selected; nameDialog.open() }
        }
        Button {
            text: t("Usuń")
            enabled: page.hasSelection
            onClicked: deleteDialog.open()
        }
        Button {
            text: t("Otwórz folder")
            onClicked: Qt.openUrlExternally(Thor.profiles_dir_url())
        }
        Item { Layout.fillWidth: true }
        Button {
            text: t("Zastosuj")
            highlighted: true
            enabled: page.hasSelection
            onClicked: page.apply(page.selected)
        }
    }

    Dialog {
        id: nameDialog
        property bool renaming: false
        anchors.centerIn: Overlay.overlay
        modal: true
        width: 420
        title: renaming ? t("Zmień nazwę profilu") : t("Zapisz bieżący stan jako profil")
        standardButtons: Dialog.Ok | Dialog.Cancel
        onOpened: { nameField.forceActiveFocus(); nameField.selectAll() }
        ColumnLayout {
            anchors.fill: parent
            Label { text: t("Nazwa profilu") + ":" }
            TextField {
                id: nameField
                Layout.fillWidth: true
                maximumLength: 60
                onAccepted: nameDialog.accept()
            }
        }
        onAccepted: {
            const name = nameField.text.trim()
            if (!name) return
            if (renaming) {
                const err = Thor.rename_profile(page.selected, name)
                page.error(err)
                if (!err) page.selected = name
            } else if (Thor.profile_exists(name)) {
                overwriteDialog.name = name
                overwriteDialog.open()
            } else {
                const err = Thor.save_profile(name)
                page.error(err)
                if (!err) page.selected = name
            }
        }
    }

    Dialog {
        id: overwriteDialog
        property string name: ""
        anchors.centerIn: Overlay.overlay
        modal: true
        title: t("Zastąpić profil?")
        standardButtons: Dialog.Yes | Dialog.No
        Label { text: t("Profil „{name}” już istnieje. Zastąpić go bieżącym stanem klawiatury?").replace("{name}", overwriteDialog.name) }
        onAccepted: {
            const err = Thor.save_profile(name)
            page.error(err)
            if (!err) page.selected = name
        }
    }

    Dialog {
        id: deleteDialog
        anchors.centerIn: Overlay.overlay
        modal: true
        title: t("Usunąć profil?")
        standardButtons: Dialog.Yes | Dialog.No
        Label { text: t("Profil „{name}” zostanie usunięty.").replace("{name}", page.selected) }
        onAccepted: page.error(Thor.delete_profile(page.selected))
    }
}
