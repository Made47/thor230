/*---------------------------------------------------------*\
| GenesisThor230ControllerDetect.cpp                        |
|                                                           |
|   Detector for Genesis Thor 230 TKL Wireless keyboard     |
|                                                           |
|   Made47                                      18 Dec 2026 |
|                                                           |
|   This file is part of the OpenRGB project                |
|   SPDX-License-Identifier: GPL-2.0-or-later               |
\*---------------------------------------------------------*/

#include <hidapi.h>
#include "DetectionManager.h"
#include "GenesisThor230Controller.h"
#include "RGBController_GenesisThor230.h"

DetectedControllers DetectGenesisThor230(hid_device_info* info, const std::string& name)
{
    DetectedControllers detected_controllers;
    hid_device*         dev;

    dev = hid_open_path(info->path);

    if(dev)
    {
        GenesisThor230Controller* controller = new GenesisThor230Controller(dev, info->path, name, info->release_number);

        /*-------------------------------------------------*\
        | Interface 1 exposes several collections - only    |
        | the one that answers the configuration read is    |
        | the lighting interface                            |
        \*-------------------------------------------------*/
        unsigned char cfg[THOR230_CFG_LEN];

        if(controller->ReadConfig(cfg))
        {
            RGBController_GenesisThor230* rgb_controller = new RGBController_GenesisThor230(controller);
            detected_controllers.push_back(rgb_controller);
        }
        else
        {
            delete controller;
        }
    }

    return(detected_controllers);
}

REGISTER_HID_DETECTOR_I("Genesis Thor 230 TKL Wireless", DetectGenesisThor230, GENESIS_THOR_230_VID, GENESIS_THOR_230_PID, 1);
