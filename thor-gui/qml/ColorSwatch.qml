import QtQuick

// Mały kwadrat koloru do szybkiego wyboru.
Rectangle {
    id: sw
    signal picked(color c)
    width: 22
    height: 22
    radius: 3
    border.color: "#555"
    border.width: 1
    opacity: enabled ? 1.0 : 0.35
    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: sw.picked(sw.color)
    }
}
