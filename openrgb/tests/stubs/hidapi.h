// Atrapa hidapi do testu protokołu (bez sprzętu).
#pragma once
#include <cstddef>
#include <cwchar>
struct hid_device_ { int x; }; typedef hid_device_ hid_device;
int hid_send_feature_report(hid_device*, const unsigned char*, size_t);
int hid_get_feature_report(hid_device*, unsigned char*, size_t);
int hid_get_serial_number_string(hid_device*, wchar_t*, size_t);
void hid_close(hid_device*);
