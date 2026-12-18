/*---------------------------------------------------------*\
| RGBController_GenesisThor230.h                            |
|                                                           |
|   RGBController for Genesis Thor 230 TKL Wireless         |
|                                                           |
|   Made47                                      18 Dec 2026 |
|                                                           |
|   This file is part of the OpenRGB project                |
|   SPDX-License-Identifier: GPL-2.0-or-later               |
\*---------------------------------------------------------*/

#pragma once

#include "RGBController.h"
#include "GenesisThor230Controller.h"

class RGBController_GenesisThor230 : public RGBController
{
public:
    RGBController_GenesisThor230(GenesisThor230Controller* controller_ptr);
    ~RGBController_GenesisThor230();

    void            SetupZones();

    void            DeviceUpdateLEDs();
    void            DeviceUpdateZoneLEDs(int zone);
    void            DeviceUpdateSingleLED(int led);

    void            DeviceUpdateMode();

private:
    GenesisThor230Controller*   controller;
    bool                        custom_active;

    void            AddEffect(std::string mode_name, unsigned char value, bool has_speed, bool has_color);
};
