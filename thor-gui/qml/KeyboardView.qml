import QtQuick
import pl.thor230

// Rysunek klawiatury TKL; malowanie lewym przyciskiem (także przeciąganiem), prawy pobiera kolor.
Rectangle {
    id: kb
    color: "#1e1e1e"
    radius: 6

    property var layout: JSON.parse(Thor.layout_json())
    property var colors: ({})          // nazwa -> "#rrggbb"
    property color brush: "#ff0000"
    signal brushPicked(color c)

    readonly property real unit: Math.min(width / 18.5, height / 6.6)
    readonly property real ox: (width - 18.25 * unit) / 2
    readonly property real oy: (height - 6.25 * unit) / 2

    function keyAt(px, py) {
        for (let i = 0; i < layout.length; ++i) {
            const k = layout[i]
            const x = ox + k.x * unit, y = oy + k.y * unit
            if (px >= x && px <= x + k.w * unit && py >= y && py <= y + unit) return k.name
        }
        return ""
    }

    function paint(name) {
        if (!name) return
        const c = {}
        for (const n in colors) c[n] = colors[n]
        c[name] = brush.toString()
        colors = c
    }

    function luminance(c) {
        const q = Qt.color(c)
        return 0.299 * q.r + 0.587 * q.g + 0.114 * q.b
    }

    Repeater {
        model: kb.layout
        Rectangle {
            required property var modelData
            readonly property string fill: kb.colors[modelData.name] || "#000000"
            x: kb.ox + modelData.x * kb.unit + 2
            y: kb.oy + modelData.y * kb.unit + 2
            width: modelData.w * kb.unit - 4
            height: kb.unit - 4
            radius: 5
            color: "#2b2b2b"
            border.color: "#555"
            Rectangle {
                anchors.fill: parent
                anchors.margins: 3
                radius: 4
                color: parent.fill
                Text {
                    anchors.centerIn: parent
                    text: modelData.label
                    font.pixelSize: Math.max(9, kb.unit / 4.2)
                    color: kb.luminance(parent.color) > 0.55 ? "#000" : "#ddd"
                }
            }
        }
    }

    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        onPressed: (m) => {
            const name = kb.keyAt(m.x, m.y)
            if (m.button === Qt.RightButton) {
                if (name) kb.brushPicked(kb.colors[name] || "#000000")
            } else {
                kb.paint(name)
            }
        }
        onPositionChanged: (m) => { if (m.buttons & Qt.LeftButton) kb.paint(kb.keyAt(m.x, m.y)) }
    }
}
