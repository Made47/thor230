import QtQuick
import pl.thor230

// Rysunek klawiatury TKL z narzędziami do malowania:
//   brush    - lewy przycisk (także przeciąganie) maluje klawisze
//   rect     - przeciągnij prostokąt: wszystkie klawisze w środku dostają kolor pędzla
//   gradient - przeciągnij linię: przejście od koloru pędzla do drugiego koloru wzdłuż linii
//   replace  - kliknięty kolor zmienia się na kolor pędzla na wszystkich klawiszach
// Prawy przycisk zawsze pobiera kolor z klawisza.
Rectangle {
    id: kb
    color: "#1e1e1e"
    radius: 6

    property var layout: JSON.parse(Thor.layout_json())
    property var colors: ({})          // nazwa -> "#rrggbb"
    property color brush: "#ff0000"
    property color brush2: "#0000ff"   // koniec gradientu
    property string tool: "brush"
    signal brushPicked(color c)
    // początek operacji myszą - historia zapamiętuje stan sprzed pierwszej zmiany
    signal strokeStarted()

    // Tryb wybierania (zakładka Klawisze): kliknięcie zaznacza klawisz zamiast go malować.
    property bool selectMode: false
    property string selected: ""
    // nazwa klawisza -> krótki opis nowej funkcji (pokazywany na klawiszu)
    property var marks: ({})
    signal keyClicked(string name)

    readonly property real unit: Math.min(width / 18.5, height / 6.6)
    readonly property real ox: (width - 18.25 * unit) / 2
    readonly property real oy: (height - 6.25 * unit) / 2

    // przeciąganie prostokąta / linii gradientu
    property bool dragging: false
    property point dragFrom: Qt.point(0, 0)
    property point dragTo: Qt.point(0, 0)

    function hex(c) {
        const q = Qt.color(c)
        const h = v => ("0" + Math.round(v * 255).toString(16)).slice(-2)
        return "#" + h(q.r) + h(q.g) + h(q.b)
    }

    function keyAt(px, py) {
        for (let i = 0; i < layout.length; ++i) {
            const k = layout[i]
            const x = ox + k.x * unit, y = oy + k.y * unit
            if (px >= x && px <= x + k.w * unit && py >= y && py <= y + unit) return k.name
        }
        return ""
    }

    function copyColors() {
        const c = {}
        for (const n in colors) c[n] = colors[n]
        return c
    }

    function paint(name) {
        if (!name || colors[name] === hex(brush)) return
        const c = copyColors()
        c[name] = hex(brush)
        colors = c
    }

    function replaceColor(name) {
        if (!name) return
        const from = colors[name] || "#000000"
        const to = hex(brush)
        const c = copyColors()
        for (const k of layout) {
            if ((colors[k.name] || "#000000") === from) c[k.name] = to
        }
        colors = c
    }

    function fillRect(a, b) {
        const x1 = Math.min(a.x, b.x), x2 = Math.max(a.x, b.x)
        const y1 = Math.min(a.y, b.y), y2 = Math.max(a.y, b.y)
        const c = copyColors()
        const col = hex(brush)
        for (const k of layout) {
            const kx = ox + k.x * unit, ky = oy + k.y * unit
            // klawisz w prostokącie, jeśli prostokąty się przecinają
            if (kx < x2 && kx + k.w * unit > x1 && ky < y2 && ky + unit > y1) c[k.name] = col
        }
        colors = c
    }

    function fillGradient(a, b) {
        const dx = b.x - a.x, dy = b.y - a.y
        const len2 = dx * dx + dy * dy
        if (len2 < 25) return
        const c1 = Qt.color(brush), c2 = Qt.color(brush2)
        const c = copyColors()
        for (const k of layout) {
            const cx = ox + (k.x + k.w / 2) * unit, cy = oy + (k.y + 0.5) * unit
            const t = Math.max(0, Math.min(1, ((cx - a.x) * dx + (cy - a.y) * dy) / len2))
            c[k.name] = hex(Qt.rgba(c1.r + (c2.r - c1.r) * t, c1.g + (c2.g - c1.g) * t, c1.b + (c2.b - c1.b) * t, 1))
        }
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
            border.color: kb.selectMode && kb.selected === modelData.name ? "#4ea3ff" : "#555"
            border.width: kb.selectMode && kb.selected === modelData.name ? 3 : 1
            Rectangle {
                anchors.fill: parent
                anchors.margins: 3
                radius: 4
                color: parent.fill
                Text {
                    anchors.centerIn: parent
                    anchors.verticalCenterOffset: mark.visible ? -kb.unit / 7 : 0
                    text: modelData.label
                    font.pixelSize: Math.max(9, kb.unit / 4.2)
                    color: kb.luminance(parent.color) > 0.55 ? "#000" : "#ddd"
                }
                Text {
                    id: mark
                    visible: kb.selectMode && text.length > 0
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: 1
                    width: parent.width - 2
                    horizontalAlignment: Text.AlignHCenter
                    elide: Text.ElideRight
                    text: kb.marks[modelData.name] || ""
                    font.pixelSize: Math.max(8, kb.unit / 5.5)
                    font.bold: true
                    color: kb.luminance(parent.color) > 0.55 ? "#000" : "#ffd27a"
                }
            }
        }
    }

    // podgląd zaznaczenia prostokątem
    Rectangle {
        visible: kb.dragging && kb.tool === "rect"
        x: Math.min(kb.dragFrom.x, kb.dragTo.x)
        y: Math.min(kb.dragFrom.y, kb.dragTo.y)
        width: Math.abs(kb.dragTo.x - kb.dragFrom.x)
        height: Math.abs(kb.dragTo.y - kb.dragFrom.y)
        color: Qt.rgba(kb.brush.r, kb.brush.g, kb.brush.b, 0.25)
        border.color: "#ffffff"
        border.width: 1
    }

    // podgląd linii gradientu
    Item {
        visible: kb.dragging && kb.tool === "gradient"
        readonly property real len: Math.hypot(kb.dragTo.x - kb.dragFrom.x, kb.dragTo.y - kb.dragFrom.y)
        x: kb.dragFrom.x
        y: kb.dragFrom.y
        rotation: Math.atan2(kb.dragTo.y - kb.dragFrom.y, kb.dragTo.x - kb.dragFrom.x) * 180 / Math.PI
        transformOrigin: Item.TopLeft
        Rectangle {
            y: -3
            width: parent.len
            height: 6
            radius: 3
            border.color: "#ffffff"
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0; color: kb.brush }
                GradientStop { position: 1; color: kb.brush2 }
            }
        }
        Rectangle { x: -6; y: -6; width: 12; height: 12; radius: 6; color: kb.brush; border.color: "#fff" }
        Rectangle { x: parent.len - 6; y: -6; width: 12; height: 12; radius: 6; color: kb.brush2; border.color: "#fff" }
    }

    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        cursorShape: kb.selectMode || kb.tool === "brush" || kb.tool === "replace" ? Qt.PointingHandCursor : Qt.CrossCursor
        onPressed: (m) => {
            const name = kb.keyAt(m.x, m.y)
            if (kb.selectMode) {
                if (name) kb.keyClicked(name)
                return
            }
            if (m.button === Qt.RightButton) {
                if (name) kb.brushPicked(kb.colors[name] || "#000000")
                return
            }
            if (kb.tool === "brush") {
                kb.strokeStarted()
                kb.paint(name)
            } else if (kb.tool === "replace") {
                kb.strokeStarted()
                kb.replaceColor(name)
            } else {
                kb.dragFrom = Qt.point(m.x, m.y)
                kb.dragTo = kb.dragFrom
                kb.dragging = true
            }
        }
        onPositionChanged: (m) => {
            if (kb.selectMode || !(m.buttons & Qt.LeftButton)) return
            if (kb.tool === "brush") kb.paint(kb.keyAt(m.x, m.y))
            else if (kb.dragging) kb.dragTo = Qt.point(m.x, m.y)
        }
        onReleased: (m) => {
            if (!kb.dragging || m.button !== Qt.LeftButton) return
            kb.dragging = false
            kb.dragTo = Qt.point(m.x, m.y)
            kb.strokeStarted()
            if (kb.tool === "rect") kb.fillRect(kb.dragFrom, kb.dragTo)
            else if (kb.tool === "gradient") kb.fillGradient(kb.dragFrom, kb.dragTo)
        }
        onCanceled: kb.dragging = false
    }
}
