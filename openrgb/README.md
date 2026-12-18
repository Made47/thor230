# OpenRGB controller for the Genesis Thor 230 TKL Wireless

*[Polski opis poniżej](#polski)*

This folder contains a native [OpenRGB](https://openrgb.org) controller for the keyboard, so it can be
synchronised with the rest of your RGB hardware. It uses the same protocol as `thorctl` / `thor-gui`
(the frames were checked byte for byte against the USB recordings of the official app).

| What | Supported |
|---|---|
| Effects | all 16 effects from the Genesis app, with brightness (0–4), speed (0–4), single color or random (multicolor) |
| Custom | per-key colors (87 keys, matrix layout for the OpenRGB keyboard view) |
| Off | yes |
| Connection | **USB cable only** (`331a:5023`); the 2.4 GHz receiver (`3554:fa09`) uses a different protocol |

The keyboard stores every change in its own memory, so the mode is called **Custom**, not *Direct*.
It is fine for setting colors, but streaming animations at a high frame rate (OpenRGB Effects plugin)
has not been tested and may wear the keyboard's flash memory.

## Building OpenRGB with the controller

```bash
git clone https://gitlab.com/CalcProgrammer1/OpenRGB.git
cp -r openrgb/Controllers/GenesisThor230Controller OpenRGB/Controllers/
cd OpenRGB
# then build as described in OpenRGB's README (qmake or CMake) – controller files are picked up automatically
```

On Linux, OpenRGB generates its own udev rules (they will include the keyboard automatically):
`sudo ./openrgb --generate-udev-rules /etc/udev/rules.d/60-openrgb.rules`, then
`sudo udevadm control --reload-rules && sudo udevadm trigger`. The `70-thor230.rules` file from this
project works too – either one gives access to the keyboard.

Don't run OpenRGB and `thor-gui` against the keyboard at the same time; both write the same settings.

## Getting it into OpenRGB itself

The files follow OpenRGB's conventions (file headers, `REGISTER_HID_DETECTOR_I`, device documentation
block) and are licensed **GPL-2.0-or-later** like OpenRGB, as stated in each file. To submit them,
open a merge request at <https://gitlab.com/CalcProgrammer1/OpenRGB> with the folder
`Controllers/GenesisThor230Controller` and a short note that it was tested on real hardware.

| File | Purpose |
|---|---|
| `GenesisThor230Controller.h/.cpp` | low-level protocol: read/write configuration, effect colors, per-key table |
| `RGBController_GenesisThor230.h/.cpp` | modes, key matrix and LED names for OpenRGB |
| `GenesisThor230ControllerDetect.cpp` | detection on USB interface 1 (only the collection that answers the configuration read) |

---

## Polski

Natywny kontroler [OpenRGB](https://openrgb.org) dla klawiatury – dzięki niemu podświetlenie można
synchronizować z resztą sprzętu RGB. Używa tego samego protokołu co `thorctl` / `thor-gui` (ramki
sprawdzone bajt w bajt z nagraniami USB oryginalnego programu).

- **Efekty:** wszystkie 16 efektów z programu Genesis, natężenie i prędkość 0–4, jeden kolor albo wielokolorowy.
- **Custom:** kolor każdego klawisza (87 klawiszy, układ matrycy do widoku klawiatury w OpenRGB).
- **Tylko kabel USB** (`331a:5023`) – odbiornik 2.4 GHz ma inny protokół.
- Klawiatura zapisuje każdą zmianę w pamięci, więc tryb nazywa się **Custom**, a nie *Direct*.
  Szybkie animacje (wtyczka OpenRGB Effects) nie były testowane i mogą zużywać pamięć flash klawiatury.

Budowanie: skopiuj katalog `Controllers/GenesisThor230Controller` do `OpenRGB/Controllers/` i zbuduj
OpenRGB zgodnie z jego instrukcją – pliki kontrolerów są dołączane automatycznie. Nie uruchamiaj
jednocześnie OpenRGB i `thor-gui`.

Pliki są na licencji **GPL-2.0-or-later** (jak OpenRGB), żeby można je było zgłosić do projektu
(merge request na <https://gitlab.com/CalcProgrammer1/OpenRGB>).
