import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import pl.thor230

ColumnLayout {
    id: page
    function t(s) { return Thor.tr(s, Thor.language + Thor.revision) }
    signal languageChosen(string code)
    spacing: 10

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

    Item { Layout.fillHeight: true }
}
