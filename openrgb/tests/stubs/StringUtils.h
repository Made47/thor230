// Atrapa StringUtils z OpenRGB.
#pragma once
#include <string>
struct StringUtils { static std::string wstring_to_string(const wchar_t*) { return ""; } };
