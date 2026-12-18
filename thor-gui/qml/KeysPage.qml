import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import pl.thor230

// Przemapowanie klawiszy i makro (tabela 0x03 i ramka 0x05, patrz thor-core/src/remap.rs).
// Zmiany zbierają się w `pending` i trafiają do klawiatury po kliknięciu „Zastosuj”.
ColumnLayout {
    function t(s) { return Thor.tr(s, Thor.language + Thor.revision) }

    id: page
    signal error(string msg)
    spacing: 8

    readonly property var options: JSON.parse(Thor.remap_options_json())
    readonly property var layoutLabels: {
        const m = {}
        for (const k of JSON.parse(Thor.layout_json())) m[k.name] = k.label
        return m
    }
    // stan zapisany (z pliku) i edytowany
    property var saved: ({})
    property var defaults: ({})
    property var pending: ({})
    property string selected: ""
    property var macroInfo: ({})

    readonly property bool dirty: JSON.stringify(page.changedOnly(pending)) !== JSON.stringify(page.changedOnly(saved))

    function changedOnly(map) {
        const out = {}
        for (const k of Object.keys(map).sort()) if (map[k] !== "default" && map[k] !== defaults[k]) out[k] = map[k]
        return out
    }

    function reload() {
        const s = {}, d = {}
        for (const e of JSON.parse(Thor.remap_json())) { s[e.key] = e.action; d[e.key] = e.default }
        saved = s
        defaults = d
        pending = Object.assign({}, s)
        macroInfo = JSON.parse(Thor.macro_json())
        editor.load()
    }

    function setAction(key, action) {
        const p = Object.assign({}, pending)
        p[key] = action
        pending = p
    }

    // ---- opisy akcji

    readonly property var mediaLabels: ({
        volup: "Głośniej", voldown: "Ciszej", mute: "Wycisz", playpause: "Odtwórz / pauza", stop: "Stop",
        next: "Następny utwór", prev: "Poprzedni utwór", mail: "Poczta", calc: "Kalkulator",
        browser: "Przeglądarka", computer: "Mój komputer", wwwhome: "Strona startowa", wwwsearch: "Wyszukiwanie"
    })
    readonly property var mouseLabels: ({
        left: "Lewy przycisk", right: "Prawy przycisk", middle: "Środkowy przycisk", back: "Wstecz", forward: "Dalej"
    })

    function keyLabel(name) { return layoutLabels[name] || name }

    // „CTRL+SHIFT+A” / „LEFTCTRL” -> {ctrl, shift, alt, win, key}
    function parseCombo(a) {
        const r = { ctrl: false, shift: false, alt: false, win: false, key: "" }
        for (const p of a.toUpperCase().split("+")) {
            if (p === "CTRL" || p.endsWith("CTRL")) r.ctrl = true
            else if (p === "SHIFT" || p.endsWith("SHIFT")) r.shift = true
            else if (p === "ALT" || p === "ALTGR" || p.endsWith("ALT")) r.alt = true
            else if (p === "WIN" || p.endsWith("META")) r.win = true
            else r.key = p
        }
        return r
    }

    function describe(a, brief) {
        if (!a || a === "default") return ""
        if (a === "off") return brief ? "✕" : t("Wyłączony")
        if (a === "fn") return "Fn"
        if (a.startsWith("media:")) { const m = a.slice(6); return brief ? "♪" : t(mediaLabels[m] || m) }
        if (a.startsWith("mouse:")) { const m = a.slice(6); return brief ? t("Mysz") : t("Mysz") + ": " + t(mouseLabels[m] || m) }
        if (a.startsWith("macro:")) {
            const rep = a.includes("x") ? a.split("x")[1] : "1"
            return (brief ? "M" : t("Makro") + " ") + (rep !== "1" ? " ×" + rep : "")
        }
        const c = parseCombo(a)
        const parts = []
        if (c.ctrl) parts.push("Ctrl")
        if (c.shift) parts.push("Shift")
        if (c.alt) parts.push("Alt")
        if (c.win) parts.push("Win")
        if (c.key) parts.push(keyLabel(c.key))
        return parts.join("+")
    }

    Label {
        text: t("Kliknij klawisz na rysunku i wybierz, co ma robić. Zmienione klawisze mają opis na dole. „Zastosuj” wysyła cały układ do klawiatury – zapisuje się w niej na stałe, także dla innych komputerów.")
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }

    KeyboardView {
        id: kb
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.minimumHeight: 150
        Layout.maximumHeight: 340
        selectMode: true
        selected: page.selected
        colors: {
            const c = {}
            for (const k in page.pending) if (page.pending[k] !== "default" && page.pending[k] !== page.defaults[k]) c[k] = "#5a3d12"
            return c
        }
        marks: {
            const m = {}
            for (const k in page.pending) if (page.pending[k] !== page.defaults[k]) m[k] = page.describe(page.pending[k], true)
            return m
        }
        onKeyClicked: (name) => { page.selected = name; editor.load() }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: 10

        // ---- funkcja zaznaczonego klawisza
        GroupBox {
            id: editor
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop
            title: page.selected ? t("Klawisz") + ": " + page.keyLabel(page.selected) : t("Kliknij klawisz na rysunku")
            enabled: page.selected.length > 0

            property bool loading: false

            function load() {
                loading = true
                const a = page.pending[page.selected] || "default"
                // pola „inny klawisz” zaczynają od bieżącej funkcji klawisza (albo domyślnej)
                const base = page.parseCombo(a === "default" || a.includes(":") || a === "off" || a === "fn" ? (page.defaults[page.selected] || "") : a)
                ctrl.checked = base.ctrl; shift.checked = base.shift; alt.checked = base.alt; win.checked = base.win
                keyBox.currentIndex = base.key ? page.options.keys.indexOf(base.key) + 1 : 0
                media.currentIndex = 0; mouse.currentIndex = 0; repeat.value = 1
                let kind = 0
                if (a === "default" || a === page.defaults[page.selected]) kind = 0
                else if (a.startsWith("media:")) { kind = 2; media.currentIndex = Math.max(0, page.options.media.indexOf(a.slice(6))) }
                else if (a.startsWith("mouse:")) { kind = 3; mouse.currentIndex = Math.max(0, page.options.mouse.indexOf(a.slice(6))) }
                else if (a.startsWith("macro:")) { kind = 4; repeat.value = Number(a.includes("x") ? a.split("x")[1] : 1) }
                else if (a === "fn") kind = 5
                else if (a === "off") kind = 6
                else kind = 1
                kindBox.currentIndex = kind
                loading = false
            }

            function store() {
                if (loading || !page.selected) return
                let a = "default"
                switch (kindBox.currentIndex) {
                case 1: {
                    const parts = []
                    if (ctrl.checked) parts.push("CTRL")
                    if (shift.checked) parts.push("SHIFT")
                    if (alt.checked) parts.push("ALT")
                    if (win.checked) parts.push("WIN")
                    if (keyBox.currentIndex > 0) parts.push(page.options.keys[keyBox.currentIndex - 1])
                    a = parts.length > 0 ? parts.join("+") : "off"
                    break
                }
                case 2: a = "media:" + page.options.media[media.currentIndex]; break
                case 3: a = "mouse:" + page.options.mouse[mouse.currentIndex]; break
                case 4: a = "macro:1" + (repeat.value > 1 ? "x" + repeat.value : ""); break
                case 5: a = "fn"; break
                case 6: a = "off"; break
                }
                page.setAction(page.selected, a)
            }

            ColumnLayout {
                anchors.fill: parent
                spacing: 6
                RowLayout {
                    Label { text: t("Funkcja") + ":" }
                    ComboBox {
                        id: kindBox
                        Layout.preferredWidth: 220
                        model: [t("Domyślna"), t("Inny klawisz / skrót"), t("Multimedia"), t("Przycisk myszy"), t("Makro"), "Fn", t("Wyłączony")]
                        onActivated: editor.store()
                    }
                    Label {
                        opacity: 0.6
                        text: page.selected ? t("domyślnie") + ": " + page.describe(page.defaults[page.selected], false) : ""
                    }
                }
                RowLayout {
                    visible: kindBox.currentIndex === 1
                    CheckBox { id: ctrl; text: "Ctrl"; onToggled: editor.store() }
                    CheckBox { id: shift; text: "Shift"; onToggled: editor.store() }
                    CheckBox { id: alt; text: "Alt"; onToggled: editor.store() }
                    CheckBox { id: win; text: "Win"; onToggled: editor.store() }
                    Label { text: "+" }
                    ComboBox {
                        id: keyBox
                        Layout.preferredWidth: 150
                        model: ["—"].concat(page.options.keys.map(k => page.keyLabel(k)))
                        onActivated: editor.store()
                    }
                }
                ComboBox {
                    id: media
                    visible: kindBox.currentIndex === 2
                    Layout.preferredWidth: 240
                    model: page.options.media.map(m => t(page.mediaLabels[m] || m))
                    onActivated: editor.store()
                }
                ComboBox {
                    id: mouse
                    visible: kindBox.currentIndex === 3
                    Layout.preferredWidth: 240
                    model: page.options.mouse.map(m => t(page.mouseLabels[m] || m))
                    onActivated: editor.store()
                }
                RowLayout {
                    visible: kindBox.currentIndex === 4
                    Label {
                        text: page.macroInfo.name !== undefined ? "„" + page.macroInfo.name + "”" : t("Najpierw zapisz makro (obok).")
                        font.bold: page.macroInfo.name !== undefined
                    }
                    Label { text: t("Powtórzenia") + ":" }
                    SpinBox { id: repeat; from: 1; to: 255; value: 1; editable: true; onValueModified: editor.store() }
                }
            }
        }

        // ---- makro
        GroupBox {
            id: macroBox
            Layout.preferredWidth: 420
            Layout.alignment: Qt.AlignTop
            title: t("Makro")

            property bool recording: false
            property var events: []
            property double lastTime: 0
            property string skipped: ""

            // Klawisz Qt -> nazwa klawisza Thor 230 (układ US; znaki z AltGr są pomijane).
            function qtKeyName(e) {
                const k = e.key
                if (k >= Qt.Key_A && k <= Qt.Key_Z) return String.fromCharCode(k)
                if (k >= Qt.Key_0 && k <= Qt.Key_9) return String.fromCharCode(k)
                if (k >= Qt.Key_F1 && k <= Qt.Key_F12) return "F" + (k - Qt.Key_F1 + 1)
                const m = {}
                m[Qt.Key_Escape] = "ESC"; m[Qt.Key_Tab] = "TAB"; m[Qt.Key_Backtab] = "TAB"
                m[Qt.Key_Backspace] = "BACKSPACE"; m[Qt.Key_Return] = "ENTER"; m[Qt.Key_Enter] = "ENTER"
                m[Qt.Key_Space] = "SPACE"; m[Qt.Key_Insert] = "INSERT"; m[Qt.Key_Delete] = "DELETE"
                m[Qt.Key_Home] = "HOME"; m[Qt.Key_End] = "END"; m[Qt.Key_PageUp] = "PAGEUP"; m[Qt.Key_PageDown] = "PAGEDOWN"
                m[Qt.Key_Left] = "LEFT"; m[Qt.Key_Right] = "RIGHT"; m[Qt.Key_Up] = "UP"; m[Qt.Key_Down] = "DOWN"
                m[Qt.Key_CapsLock] = "CAPSLOCK"; m[Qt.Key_Shift] = "LEFTSHIFT"; m[Qt.Key_Control] = "LEFTCTRL"
                m[Qt.Key_Alt] = "LEFTALT"; m[Qt.Key_AltGr] = "RIGHTALT"; m[Qt.Key_Meta] = "LEFTMETA"
                m[Qt.Key_Menu] = "COMPOSE"; m[Qt.Key_Print] = "SYSRQ"; m[Qt.Key_ScrollLock] = "SCROLLLOCK"; m[Qt.Key_Pause] = "PAUSE"
                m[Qt.Key_Minus] = "MINUS"; m[Qt.Key_Underscore] = "MINUS"; m[Qt.Key_Equal] = "EQUAL"; m[Qt.Key_Plus] = "EQUAL"
                m[Qt.Key_BracketLeft] = "LEFTBRACE"; m[Qt.Key_BraceLeft] = "LEFTBRACE"
                m[Qt.Key_BracketRight] = "RIGHTBRACE"; m[Qt.Key_BraceRight] = "RIGHTBRACE"
                m[Qt.Key_Backslash] = "BACKSLASH"; m[Qt.Key_Bar] = "BACKSLASH"
                m[Qt.Key_Semicolon] = "SEMICOLON"; m[Qt.Key_Colon] = "SEMICOLON"
                m[Qt.Key_Apostrophe] = "APOSTROPHE"; m[Qt.Key_QuoteDbl] = "APOSTROPHE"
                m[Qt.Key_Comma] = "COMMA"; m[Qt.Key_Less] = "COMMA"; m[Qt.Key_Period] = "DOT"; m[Qt.Key_Greater] = "DOT"
                m[Qt.Key_Slash] = "SLASH"; m[Qt.Key_Question] = "SLASH"; m[Qt.Key_QuoteLeft] = "GRAVE"; m[Qt.Key_AsciiTilde] = "GRAVE"
                m[Qt.Key_Exclam] = "1"; m[Qt.Key_At] = "2"; m[Qt.Key_NumberSign] = "3"; m[Qt.Key_Dollar] = "4"; m[Qt.Key_Percent] = "5"
                m[Qt.Key_AsciiCircum] = "6"; m[Qt.Key_Ampersand] = "7"; m[Qt.Key_Asterisk] = "8"; m[Qt.Key_ParenLeft] = "9"; m[Qt.Key_ParenRight] = "0"
                return m[k] || ""
            }

            function startRecording() {
                events = []
                skipped = ""
                lastTime = 0
                recording = true
                recorder.forceActiveFocus()
            }

            function stopRecording() {
                recording = false
                // pauza po zdarzeniu = czas do następnego
                const parts = []
                for (let i = 0; i < events.length; ++i) {
                    const d = i + 1 < events.length ? Math.min(65535, Math.round(events[i + 1].time - events[i].time)) : 0
                    parts.push((events[i].down ? "+" : "-") + events[i].key + " " + d + "ms")
                }
                if (parts.length > 0) sequence.text = parts.join(" ")
            }

            function record(e, down) {
                if (e.isAutoRepeat) { e.accepted = true; return }
                const name = qtKeyName(e)
                e.accepted = true
                if (!name) { skipped = e.text || "?"; return }
                events = events.concat([{ key: name, down: down, time: Date.now() }])
                if (events.length >= 100) stopRecording()
            }

            ColumnLayout {
                anchors.fill: parent
                spacing: 6
                Item {
                    id: recorder
                    Layout.preferredWidth: 0
                    Layout.preferredHeight: 0
                    focus: macroBox.recording
                    Keys.onPressed: (e) => { if (macroBox.recording) macroBox.record(e, true) }
                    Keys.onReleased: (e) => { if (macroBox.recording) macroBox.record(e, false) }
                    onActiveFocusChanged: if (!activeFocus && macroBox.recording) macroBox.stopRecording()
                }
                RowLayout {
                    Label { text: t("Nazwa") + ":" }
                    TextField {
                        id: macroName
                        Layout.fillWidth: true
                        maximumLength: 30
                        text: page.macroInfo.name || ""
                        placeholderText: t("np. Podpis")
                    }
                }
                TextField {
                    id: sequence
                    Layout.fillWidth: true
                    text: page.macroInfo.sequence || ""
                    placeholderText: "+CTRL C -CTRL   A B C   100ms"
                    font.family: "monospace"
                }
                Label {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    opacity: 0.6
                    font.pointSize: 9
                    text: macroBox.recording
                          ? t("Nagrywanie… naciskaj klawisze (zapisywane są też przerwy). Kliknij „Zatrzymaj”, gdy skończysz.") + (macroBox.skipped ? "  " + t("Pominięto nieznany klawisz:") + " " + macroBox.skipped : "")
                          : t("A B = stuknięcia, +CTRL / -CTRL = wciśnij / puść, 100ms = pauza po poprzednim zdarzeniu.")
                }
                RowLayout {
                    Button {
                        text: macroBox.recording ? t("Zatrzymaj") + " (" + macroBox.events.length + ")" : "● " + t("Nagraj")
                        onClicked: macroBox.recording ? macroBox.stopRecording() : macroBox.startRecording()
                    }
                    Item { Layout.fillWidth: true }
                    Button {
                        text: t("Usuń")
                        enabled: !macroBox.recording && page.macroInfo.name !== undefined
                        onClicked: { page.error(Thor.delete_macro()); page.reload() }
                    }
                    Button {
                        text: t("Zapisz makro")
                        enabled: !macroBox.recording && sequence.text.trim().length > 0
                        onClicked: {
                            const err = Thor.save_macro(macroName.text.trim() || "Makro", sequence.text)
                            page.error(err)
                            if (!err) page.reload()
                        }
                    }
                }
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        Button {
            text: t("Przywróć wszystkie domyślne")
            onClicked: {
                const p = {}
                for (const k in page.pending) p[k] = "default"
                page.pending = p
                editor.load()
            }
        }
        Button {
            text: t("Cofnij zmiany")
            enabled: page.dirty
            onClicked: { page.pending = Object.assign({}, page.saved); editor.load() }
        }
        Label {
            visible: page.dirty
            text: t("Niezastosowane zmiany")
            color: "#d08a20"
        }
        Item { Layout.fillWidth: true }
        Button {
            text: t("Zastosuj")
            highlighted: true
            enabled: page.dirty
            onClicked: {
                const err = Thor.apply_remap(JSON.stringify(page.changedOnly(page.pending)))
                page.error(err)
                if (!err) page.reload()
            }
        }
    }

    Component.onCompleted: reload()
}
