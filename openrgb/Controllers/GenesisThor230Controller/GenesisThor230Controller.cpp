/*---------------------------------------------------------*\
| GenesisThor230Controller.cpp                              |
|                                                           |
|   Driver for Genesis Thor 230 TKL Wireless keyboard       |
|   (USB cable mode, 331A:5023)                             |
|                                                           |
|   Made47                                      18 Dec 2026 |
|                                                           |
|   This file is part of the OpenRGB project                |
|   SPDX-License-Identifier: GPL-2.0-or-later               |
\*---------------------------------------------------------*/

#include <chrono>
#include <cstring>
#include <thread>
#include "GenesisThor230Controller.h"
#include "StringUtils.h"

/*---------------------------------------------------------*\
| Protocol (worked out from USB captures of the official    |
| Genesis software, see github.com/Made47/thor230):         |
|                                                           |
| Configuration block (128 bytes, ends with 5A A5):         |
|   [9]        1 = custom (per-key) mode                    |
|   [10]       effect number                                |
|   [56 + 2e]  brightness of effect e (0-4)                 |
|   [57 + 2e]  (speed << 4) | color (0 = single, 7 = random)|
|                                                           |
| Effect color table (512 bytes, 5A A5 at offset 506):      |
|   effect e has 7 RGB colors from offset 21 * e,           |
|   slot 0 is the color used in single color mode.          |
|   The table cannot be read back from the keyboard.        |
|                                                           |
| Per-key table (384 bytes): R[0..125] G[126..251]          |
|   B[252..377], key index = 6 * column + row               |
\*---------------------------------------------------------*/

static const unsigned char default_palette[7][3] =
{
    { 0xFF, 0x00, 0x00 },
    { 0x00, 0xFF, 0x00 },
    { 0x00, 0x00, 0xFF },
    { 0xFF, 0xFF, 0x00 },
    { 0xFF, 0x00, 0xFF },
    { 0x00, 0xFF, 0xFF },
    { 0xFF, 0xFF, 0xFF },
};

GenesisThor230Controller::GenesisThor230Controller(hid_device* dev_handle, const char* path, std::string dev_name, unsigned short release)
{
    dev         = dev_handle;
    location    = path;
    name        = dev_name;
    bcd_device  = release;

    /*-----------------------------------------------------*\
    | Same default color table as the Genesis software      |
    \*-----------------------------------------------------*/
    memset(colors, 0x00, sizeof(colors));
    for(unsigned int effect = 1; effect < 14; effect++)
    {
        for(unsigned int slot = 0; slot < 7; slot++)
        {
            memcpy(&colors[3 * (7 * effect + slot)], default_palette[slot], 3);
        }
    }
    colors[506] = 0x5A;
    colors[507] = 0xA5;
}

GenesisThor230Controller::~GenesisThor230Controller()
{
    hid_close(dev);
}

std::string GenesisThor230Controller::GetLocation()
{
    return("HID: " + location);
}

std::string GenesisThor230Controller::GetName()
{
    return(name);
}

std::string GenesisThor230Controller::GetSerial()
{
    wchar_t serial_string[HID_MAX_STR];
    int ret = hid_get_serial_number_string(dev, serial_string, HID_MAX_STR);

    if(ret != 0)
    {
        return("");
    }

    return(StringUtils::wstring_to_string(serial_string));
}

std::string GenesisThor230Controller::GetFirmwareVersion()
{
    /*-----------------------------------------------------*\
    | bcdDevice, shown like the Genesis software: 0800 ->   |
    | V8.0.0                                                |
    \*-----------------------------------------------------*/
    unsigned short bcd = bcd_device;
    return("V" + std::to_string(((bcd >> 12) & 0x0F) * 10 + ((bcd >> 8) & 0x0F)) + "."
               + std::to_string((bcd >> 4) & 0x0F) + "." + std::to_string(bcd & 0x0F));
}

void GenesisThor230Controller::SendFrame(unsigned char cmd, unsigned short length, const unsigned char* data, unsigned int data_len)
{
    unsigned char buf[THOR230_FRAME_LEN];

    memset(buf, 0x00, sizeof(buf));
    buf[0] = 0x06;
    buf[1] = cmd;
    buf[4] = 0x01;
    buf[6] = length & 0xFF;
    buf[7] = length >> 8;

    if(data != nullptr)
    {
        memcpy(&buf[8], data, data_len);
    }

    hid_send_feature_report(dev, buf, sizeof(buf));
}

bool GenesisThor230Controller::ReadConfig(unsigned char* cfg)
{
    unsigned char buf[THOR230_FRAME_LEN];

    SendFrame(THOR230_CMD_READ_CFG, THOR230_CFG_LEN, nullptr, 0);
    std::this_thread::sleep_for(std::chrono::milliseconds(50));

    memset(buf, 0x00, sizeof(buf));
    buf[0] = 0x06;

    int ret = hid_get_feature_report(dev, buf, sizeof(buf));

    if(ret < 8 + THOR230_CFG_LEN || buf[1] != THOR230_CMD_READ_CFG)
    {
        return(false);
    }

    if(buf[8 + THOR230_CFG_LEN - 2] != 0x5A || buf[8 + THOR230_CFG_LEN - 1] != 0xA5)
    {
        return(false);
    }

    memcpy(cfg, &buf[8], THOR230_CFG_LEN);
    return(true);
}

void GenesisThor230Controller::SetMode(unsigned char mode, unsigned char brightness, unsigned char speed, bool random, const unsigned char* rgb)
{
    unsigned char cfg[THOR230_CFG_LEN];

    /*-----------------------------------------------------*\
    | Read-modify-write, like the Genesis software. Never   |
    | write a block that was not read correctly.            |
    \*-----------------------------------------------------*/
    if(!ReadConfig(cfg))
    {
        return;
    }

    cfg[9]  = (mode == THOR230_MODE_CUSTOM) ? 1 : 0;
    cfg[10] = mode;

    bool has_params = (mode != THOR230_MODE_OFF) && (mode != THOR230_MODE_CUSTOM);

    if(has_params)
    {
        unsigned int pair = 56 + 2 * mode;

        cfg[pair]       = brightness;
        cfg[pair + 1]   = (speed << 4) | (random ? 0x07 : 0x00);
    }

    SendFrame(THOR230_CMD_WRITE_CFG, THOR230_CFG_LEN, cfg, THOR230_CFG_LEN);

    if(has_params && !random && rgb != nullptr)
    {
        memcpy(&colors[21 * mode], rgb, 3);
        SendFrame(THOR230_CMD_WRITE_COLORS, THOR230_COLORS_LEN, colors, THOR230_COLORS_LEN);
    }
}

void GenesisThor230Controller::SetPerKey(const unsigned char* table)
{
    SendFrame(THOR230_CMD_WRITE_PERKEY, THOR230_PERKEY_LEN, table, THOR230_PERKEY_LEN);
}
