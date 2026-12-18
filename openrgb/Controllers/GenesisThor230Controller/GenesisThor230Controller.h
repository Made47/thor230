/*---------------------------------------------------------*\
| GenesisThor230Controller.h                                |
|                                                           |
|   Driver for Genesis Thor 230 TKL Wireless keyboard       |
|   (USB cable mode, 331A:5023)                             |
|                                                           |
|   Made47                                      18 Dec 2026 |
|                                                           |
|   This file is part of the OpenRGB project                |
|   SPDX-License-Identifier: GPL-2.0-or-later               |
\*---------------------------------------------------------*/

#pragma once

#include <string>
#include <hidapi.h>

#define GENESIS_THOR_230_VID                0x331A
#define GENESIS_THOR_230_PID                0x5023
#define HID_MAX_STR                         255

/*---------------------------------------------------------*\
| Every transfer is a 520 byte feature report (ID 0x06):    |
|   06 CMD 00 00 01 00 LEN_lo LEN_hi | data                 |
\*---------------------------------------------------------*/
#define THOR230_FRAME_LEN                   520
#define THOR230_CFG_LEN                     128
#define THOR230_COLORS_LEN                  512
#define THOR230_PERKEY_LEN                  384
#define THOR230_PERKEY_SLOTS                126

enum
{
    THOR230_CMD_WRITE_PERKEY                = 0x06, /* per-key table, planar R/G/B      */
    THOR230_CMD_WRITE_CFG                   = 0x04, /* 128 byte configuration block      */
    THOR230_CMD_WRITE_COLORS                = 0x0A, /* 7 colors for every effect         */
    THOR230_CMD_READ_CFG                    = 0x84, /* then GET_FEATURE 0x06             */
};

enum
{
    THOR230_MODE_OFF                        = 0x00,
    THOR230_MODE_STATIC                     = 0x01,
    THOR230_MODE_BREATHING                  = 0x02,
    THOR230_MODE_NEON                       = 0x03,
    THOR230_MODE_REACTIVE_BEAM              = 0x04,
    THOR230_MODE_RAINDROPS                  = 0x05,
    THOR230_MODE_RAINBOW_RING               = 0x06,
    THOR230_MODE_REACTIVE_SHOCKWAVE         = 0x07,
    THOR230_MODE_TWINKLING_STARS            = 0x08,
    THOR230_MODE_REACTIVE_SINGLE            = 0x09,
    THOR230_MODE_SNAKE                      = 0x0A,
    THOR230_MODE_PRISMO                     = 0x0B,
    THOR230_MODE_REACTIVE_SINGLE_2          = 0x0C,
    THOR230_MODE_SINE_WAVE                  = 0x0D,
    THOR230_MODE_RADAR                      = 0x0F,
    THOR230_MODE_RISING_RAINBOW             = 0x10,
    THOR230_MODE_BLOOMING_FLOWER            = 0x11,
    THOR230_MODE_CUSTOM                     = 0x15,
};

#define THOR230_BRIGHTNESS_MIN              0
#define THOR230_BRIGHTNESS_MAX              4
#define THOR230_SPEED_MIN                   0
#define THOR230_SPEED_MAX                   4

class GenesisThor230Controller
{
public:
    GenesisThor230Controller(hid_device* dev_handle, const char* path, std::string dev_name, unsigned short release);
    ~GenesisThor230Controller();

    std::string     GetLocation();
    std::string     GetName();
    std::string     GetSerial();
    std::string     GetFirmwareVersion();

    bool            ReadConfig(unsigned char* cfg);
    void            SetMode(unsigned char mode, unsigned char brightness, unsigned char speed, bool random, const unsigned char* rgb);
    void            SetPerKey(const unsigned char* table);

private:
    hid_device*     dev;
    std::string     location;
    std::string     name;
    unsigned short  bcd_device;
    unsigned char   colors[THOR230_COLORS_LEN];

    void            SendFrame(unsigned char cmd, unsigned short length, const unsigned char* data, unsigned int data_len);
};
