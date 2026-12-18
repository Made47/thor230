import QtQuick
import pl.thor230

// Sprawdzanie nowej wersji w GitHub Releases (github.com/Made47/thor230).
// Automatycznie najwyżej raz na dobę (ustawienie „check_updates”), ręcznie przyciskiem w Ustawieniach.
// Wysyłane jest tylko zwykłe zapytanie HTTPS do api.github.com - bez żadnych danych o użytkowniku.
QtObject {
    id: upd

    readonly property string repo: "Made47/thor230"
    readonly property string releasesUrl: "https://github.com/" + repo + "/releases"

    property bool checking: false
    property bool available: false
    property bool dismissed: false
    property string latestTag: ""
    property string latestUrl: releasesUrl
    // "" | "uptodate" | "available" | "error"
    property string lastResult: ""
    property string lastError: ""

    function checkIfDue() {
        if (!Thor.setting_bool("check_updates", true)) return
        const last = Number(Thor.setting_str("last_update_check")) || 0
        if (Date.now() - last < 24 * 3600 * 1000) {
            // wynik z ostatniego sprawdzenia (bez pytania sieci)
            const tag = Thor.setting_str("latest_tag")
            if (tag && Thor.is_newer_version(tag) && tag !== Thor.setting_str("skipped_version")) {
                latestTag = tag
                latestUrl = Thor.setting_str("latest_url") || releasesUrl
                available = true
            }
            return
        }
        check(false)
    }

    // manual = true: pokaż także wersję pominiętą wcześniej
    function check(manual) {
        if (checking) return
        checking = true
        const xhr = new XMLHttpRequest()
        xhr.onreadystatechange = function() {
            if (xhr.readyState !== XMLHttpRequest.DONE) return
            checking = false
            if (xhr.status === 200) {
                Thor.set_setting_str("last_update_check", String(Date.now()))
                let data = {}
                try { data = JSON.parse(xhr.responseText) } catch (e) {}
                const tag = data.tag_name || ""
                const url = data.html_url || releasesUrl
                Thor.set_setting_str("latest_tag", tag)
                Thor.set_setting_str("latest_url", url)
                latestTag = tag
                latestUrl = url
                const skipped = !manual && tag === Thor.setting_str("skipped_version")
                available = tag.length > 0 && Thor.is_newer_version(tag) && !skipped
                if (manual) dismissed = false
                lastResult = (tag.length > 0 && Thor.is_newer_version(tag)) ? "available" : "uptodate"
            } else if (xhr.status === 404) {
                // brak opublikowanych wydań
                Thor.set_setting_str("last_update_check", String(Date.now()))
                available = false
                lastResult = "uptodate"
            } else {
                lastResult = "error"
                lastError = xhr.status > 0 ? "HTTP " + xhr.status : ""
            }
        }
        xhr.open("GET", Thor.update_api_url())
        xhr.setRequestHeader("Accept", "application/vnd.github+json")
        xhr.setRequestHeader("User-Agent", "thor230-gui/" + Thor.version())
        xhr.send()
    }

    function skip() {
        Thor.set_setting_str("skipped_version", latestTag)
        available = false
    }
}
