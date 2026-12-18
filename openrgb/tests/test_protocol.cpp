// Test kontrolera OpenRGB: ramki muszą być identyczne z nagraniami USB programu Genesis
// (te same wektory co w thor-core/src/tests.rs). Uruchomienie: bash openrgb/tests/run.sh
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>
#include "GenesisThor230Controller.h"
#include "vectors.h"
static std::vector<std::vector<unsigned char>> sent;
static std::vector<unsigned char> get_resp;
int hid_send_feature_report(hid_device*, const unsigned char* d, size_t n) { sent.emplace_back(d, d + n); return (int)n; }
int hid_get_feature_report(hid_device*, unsigned char* d, size_t n) { memcpy(d, get_resp.data(), n); return (int)n; }
int hid_get_serial_number_string(hid_device*, wchar_t*, size_t) { return -1; }
void hid_close(hid_device*) {}
static std::vector<unsigned char> hx(const char* s) { std::vector<unsigned char> v(520, 0); for (size_t i = 0; s[2*i]; i++) { unsigned x; sscanf(s + 2*i, "%2x", &x); v[i] = x; } return v; }
static int fails = 0;
static void check(bool ok, const char* what) { printf("%s %s\n", ok ? "OK  " : "FAIL", what); if (!ok) fails++; }
int main() {
    hid_device d;
    GenesisThor230Controller c(&d, "test", "Thor", 0x0800);
    check(c.GetFirmwareVersion() == "V8.0.0", "firmware V8.0.0");
    GenesisThor230Controller c2(&d, "test", "Thor", 0x2008);
    check(c2.GetFirmwareVersion() == "V20.0.8", "firmware V20.0.8");

    // Statyczny czerwony (parametry jak w odczytanym bloku)
    get_resp = hx(RED_GET); sent.clear();
    unsigned char cfg[128]; c.ReadConfig(cfg);
    sent.clear();
    unsigned char red[3] = {0xff, 0, 0};
    c.SetMode(1, cfg[58], cfg[59] >> 4, false, red);
    check(sent.size() == 3, "static: 0x84, 0x04, 0x0a");
    check(sent[1] == hx(RED_04), "static red 0x04 == nagranie");
    check(sent[2][1] == 0x0a && sent[2][8 + 21] == 0xff && sent[2][8 + 22] == 0 && sent[2][8 + 506] == 0x5a && sent[2][8 + 507] == 0xa5, "static red 0x0a: kolor efektu 1 i znacznik 5a a5");

    // Statyczny wielokolorowy
    get_resp = hx(MULTI_GET); c.ReadConfig(cfg); sent.clear();
    c.SetMode(1, cfg[58], cfg[59] >> 4, true, nullptr);
    check(sent.size() == 2 && sent[1] == hx(MULTI_04), "multicolor 0x04 == nagranie, bez 0x0a");

    // Własny: A czerwone (indeks 9)
    get_resp = hx(PK_A_GET); sent.clear();
    c.SetMode(0x15, 0, 0, false, nullptr);
    unsigned char table[384] = {0}; table[9] = 0xff;
    c.SetPerKey(table);
    check(sent[1] == hx(PK_A_04), "custom 0x04 == nagranie");
    check(sent[2] == hx(PK_A_06), "per-key A 0x06 == nagranie");
    return fails;
}
