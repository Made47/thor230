/*---------------------------------------------------------*\
| RGBController_GenesisThor230.cpp                          |
|                                                           |
|   RGBController for Genesis Thor 230 TKL Wireless         |
|                                                           |
|   Made47                                      18 Dec 2026 |
|                                                           |
|   This file is part of the OpenRGB project                |
|   SPDX-License-Identifier: GPL-2.0-or-later               |
\*---------------------------------------------------------*/

#include <cstring>
#include "RGBControllerKeyNames.h"
#include "RGBController_GenesisThor230.h"

/**------------------------------------------------------------------*\
    @name Genesis Thor 230 TKL Wireless
    @category Keyboard
    @type USB
    @save :white_check_mark:
    @direct :x:
    @effects :white_check_mark:
    @detectors DetectGenesisThor230
    @comment Only works with the USB cable connected (331A:5023).
    The 2.4 GHz receiver (3554:FA09) uses a different protocol.
    Custom mode stores per-key colors in the keyboard.
\*-------------------------------------------------------------------*/

#define NA  0xFFFFFFFF

static unsigned int matrix_map[6][18] =
{
    {   0,  NA,   1,   2,   3,   4,  NA,   5,   6,   7,   8,   9,  10,  11,  12,  13,  14,  15 },
    {  16,  17,  18,  19,  20,  21,  22,  23,  24,  25,  26,  27,  28,  29,  NA,  30,  31,  32 },
    {  33,  NA,  34,  35,  36,  37,  38,  39,  40,  41,  42,  43,  44,  45,  46,  47,  48,  49 },
    {  50,  NA,  51,  52,  53,  54,  55,  56,  57,  58,  59,  60,  61,  62,  NA,  NA,  NA,  NA },
    {  63,  NA,  64,  65,  66,  67,  68,  69,  70,  71,  72,  73,  74,  NA,  NA,  NA,  75,  NA },
    {  76,  77,  NA,  78,  79,  NA,  NA,  NA,  NA,  NA,  80,  81,  NA,  82,  83,  84,  85,  86 },
};

struct thor230_led
{
    const char*     name;
    unsigned char   index;      /* 6 * column + row in the keyboard matrix */
};

static const thor230_led thor230_leds[] =
{
    { KEY_EN_ESCAPE,              0 },
    { KEY_EN_F1,                 12 },
    { KEY_EN_F2,                 18 },
    { KEY_EN_F3,                 24 },
    { KEY_EN_F4,                 30 },
    { KEY_EN_F5,                 36 },
    { KEY_EN_F6,                 42 },
    { KEY_EN_F7,                 48 },
    { KEY_EN_F8,                 54 },
    { KEY_EN_F9,                 60 },
    { KEY_EN_F10,                66 },
    { KEY_EN_F11,                72 },
    { KEY_EN_F12,                78 },
    { KEY_EN_PRINT_SCREEN,       84 },
    { KEY_EN_SCROLL_LOCK,        90 },
    { KEY_EN_PAUSE_BREAK,        96 },
    { KEY_EN_BACK_TICK,           1 },
    { KEY_EN_1,                   7 },
    { KEY_EN_2,                  13 },
    { KEY_EN_3,                  19 },
    { KEY_EN_4,                  25 },
    { KEY_EN_5,                  31 },
    { KEY_EN_6,                  37 },
    { KEY_EN_7,                  43 },
    { KEY_EN_8,                  49 },
    { KEY_EN_9,                  55 },
    { KEY_EN_0,                  61 },
    { KEY_EN_MINUS,              67 },
    { KEY_EN_EQUALS,             73 },
    { KEY_EN_BACKSPACE,          79 },
    { KEY_EN_INSERT,             85 },
    { KEY_EN_HOME,               91 },
    { KEY_EN_PAGE_UP,            97 },
    { KEY_EN_TAB,                 2 },
    { KEY_EN_Q,                   8 },
    { KEY_EN_W,                  14 },
    { KEY_EN_E,                  20 },
    { KEY_EN_R,                  26 },
    { KEY_EN_T,                  32 },
    { KEY_EN_Y,                  38 },
    { KEY_EN_U,                  44 },
    { KEY_EN_I,                  50 },
    { KEY_EN_O,                  56 },
    { KEY_EN_P,                  62 },
    { KEY_EN_LEFT_BRACKET,       68 },
    { KEY_EN_RIGHT_BRACKET,      74 },
    { KEY_EN_ANSI_BACK_SLASH,    80 },
    { KEY_EN_DELETE,             86 },
    { KEY_EN_END,                92 },
    { KEY_EN_PAGE_DOWN,          98 },
    { KEY_EN_CAPS_LOCK,           3 },
    { KEY_EN_A,                   9 },
    { KEY_EN_S,                  15 },
    { KEY_EN_D,                  21 },
    { KEY_EN_F,                  27 },
    { KEY_EN_G,                  33 },
    { KEY_EN_H,                  39 },
    { KEY_EN_J,                  45 },
    { KEY_EN_K,                  51 },
    { KEY_EN_L,                  57 },
    { KEY_EN_SEMICOLON,          63 },
    { KEY_EN_QUOTE,              69 },
    { KEY_EN_ANSI_ENTER,         81 },
    { KEY_EN_LEFT_SHIFT,          4 },
    { KEY_EN_Z,                  10 },
    { KEY_EN_X,                  16 },
    { KEY_EN_C,                  22 },
    { KEY_EN_V,                  28 },
    { KEY_EN_B,                  34 },
    { KEY_EN_N,                  40 },
    { KEY_EN_M,                  46 },
    { KEY_EN_COMMA,              52 },
    { KEY_EN_PERIOD,             58 },
    { KEY_EN_FORWARD_SLASH,      64 },
    { KEY_EN_RIGHT_SHIFT,        82 },
    { KEY_EN_UP_ARROW,           94 },
    { KEY_EN_LEFT_CONTROL,        5 },
    { KEY_EN_LEFT_WINDOWS,       11 },
    { KEY_EN_LEFT_ALT,           17 },
    { KEY_EN_SPACE,              35 },
    { KEY_EN_RIGHT_ALT,          53 },
    { KEY_EN_RIGHT_FUNCTION,     59 },
    { KEY_EN_MENU,               65 },
    { KEY_EN_RIGHT_CONTROL,      83 },
    { KEY_EN_LEFT_ARROW,         89 },
    { KEY_EN_DOWN_ARROW,         95 },
    { KEY_EN_RIGHT_ARROW,       101 },
};

RGBController_GenesisThor230::RGBController_GenesisThor230(GenesisThor230Controller* controller_ptr)
{
    controller                      = controller_ptr;
    custom_active                   = false;

    name                            = controller->GetName();
    vendor                          = "Genesis";
    type                            = DEVICE_TYPE_KEYBOARD;
    description                     = "Genesis Thor 230 TKL Wireless (USB)";
    location                        = controller->GetLocation();
    serial                          = controller->GetSerial();
    version                         = controller->GetFirmwareVersion();

    /*-----------------------------------------------------*\
    | Custom: per-key colors, stored in the keyboard        |
    \*-----------------------------------------------------*/
    mode Custom;
    Custom.name                     = "Custom";
    Custom.value                    = THOR230_MODE_CUSTOM;
    Custom.flags                    = MODE_FLAG_HAS_PER_LED_COLOR | MODE_FLAG_AUTOMATIC_SAVE;
    Custom.color_mode               = MODE_COLORS_PER_LED;
    modes.push_back(Custom);

    AddEffect("Static",                     THOR230_MODE_STATIC,             false, true );
    AddEffect("Breathing",                  THOR230_MODE_BREATHING,          true,  true );
    AddEffect("Neon",                       THOR230_MODE_NEON,               true,  false);
    AddEffect("Reactive Beam",              THOR230_MODE_REACTIVE_BEAM,      true,  true );
    AddEffect("Raindrops",                  THOR230_MODE_RAINDROPS,          true,  true );
    AddEffect("Rainbow Ring",               THOR230_MODE_RAINBOW_RING,       true,  true );
    AddEffect("Reactive Shockwave",         THOR230_MODE_REACTIVE_SHOCKWAVE, true,  true );
    AddEffect("Twinkling Stars",            THOR230_MODE_TWINKLING_STARS,    true,  true );
    AddEffect("Reactive Single Key",        THOR230_MODE_REACTIVE_SINGLE,    true,  true );
    AddEffect("Snake",                      THOR230_MODE_SNAKE,              true,  true );
    AddEffect("Prismo",                     THOR230_MODE_PRISMO,             true,  true );
    AddEffect("Reactive Single Key 2",      THOR230_MODE_REACTIVE_SINGLE_2,  true,  true );
    AddEffect("Sine Wave",                  THOR230_MODE_SINE_WAVE,          true,  true );
    AddEffect("Radar",                      THOR230_MODE_RADAR,              true,  false);
    AddEffect("Rising Rainbow",             THOR230_MODE_RISING_RAINBOW,     true,  false);
    AddEffect("Blooming Flower",            THOR230_MODE_BLOOMING_FLOWER,    true,  false);

    mode Off;
    Off.name                        = "Off";
    Off.value                       = THOR230_MODE_OFF;
    Off.flags                       = MODE_FLAG_AUTOMATIC_SAVE;
    Off.color_mode                  = MODE_COLORS_NONE;
    modes.push_back(Off);

    SetupZones();

    /*-----------------------------------------------------*\
    | Start in the mode the keyboard is currently in        |
    \*-----------------------------------------------------*/
    active_mode                     = 0;

    unsigned char cfg[THOR230_CFG_LEN];

    if(controller->ReadConfig(cfg))
    {
        for(std::size_t mode_idx = 0; mode_idx < modes.size(); mode_idx++)
        {
            if(modes[mode_idx].value == cfg[10])
            {
                active_mode = (int)mode_idx;

                if(modes[mode_idx].flags & MODE_FLAG_HAS_BRIGHTNESS)
                {
                    unsigned int pair = 56 + 2 * cfg[10];

                    modes[mode_idx].brightness = cfg[pair] > THOR230_BRIGHTNESS_MAX ? THOR230_BRIGHTNESS_MAX : cfg[pair];

                    if(modes[mode_idx].flags & MODE_FLAG_HAS_SPEED)
                    {
                        unsigned char speed = cfg[pair + 1] >> 4;
                        modes[mode_idx].speed = speed > THOR230_SPEED_MAX ? THOR230_SPEED_MAX : speed;
                    }

                    if((modes[mode_idx].flags & MODE_FLAG_HAS_RANDOM_COLOR) && (cfg[pair + 1] & 0x0F) == 0x07)
                    {
                        modes[mode_idx].color_mode = MODE_COLORS_RANDOM;
                    }
                }
                break;
            }
        }
    }

    custom_active                   = (modes[active_mode].value == THOR230_MODE_CUSTOM);
}

RGBController_GenesisThor230::~RGBController_GenesisThor230()
{
    Shutdown();

    delete controller;
}

void RGBController_GenesisThor230::AddEffect(std::string mode_name, unsigned char value, bool has_speed, bool has_color)
{
    mode new_mode;
    new_mode.name                   = mode_name;
    new_mode.value                  = value;
    new_mode.flags                  = MODE_FLAG_HAS_BRIGHTNESS | MODE_FLAG_AUTOMATIC_SAVE;
    new_mode.brightness_min         = THOR230_BRIGHTNESS_MIN;
    new_mode.brightness_max         = THOR230_BRIGHTNESS_MAX;
    new_mode.brightness             = THOR230_BRIGHTNESS_MAX;

    if(has_speed)
    {
        new_mode.flags             |= MODE_FLAG_HAS_SPEED;
        new_mode.speed_min          = THOR230_SPEED_MIN;
        new_mode.speed_max          = THOR230_SPEED_MAX;
        new_mode.speed              = (THOR230_SPEED_MIN + THOR230_SPEED_MAX) / 2;
    }

    if(has_color)
    {
        new_mode.flags             |= MODE_FLAG_HAS_MODE_SPECIFIC_COLOR | MODE_FLAG_HAS_RANDOM_COLOR;
        new_mode.colors_min         = 1;
        new_mode.colors_max         = 1;
        new_mode.color_mode         = MODE_COLORS_MODE_SPECIFIC;
        new_mode.colors.resize(1);
        new_mode.colors[0]          = ToRGBColor(0x00, 0xB7, 0xFF);
    }
    else
    {
        new_mode.color_mode         = MODE_COLORS_NONE;
    }

    modes.push_back(new_mode);
}

void RGBController_GenesisThor230::SetupZones()
{
    zone new_zone;
    new_zone.name                   = ZONE_EN_KEYBOARD;
    new_zone.type                   = ZONE_TYPE_MATRIX;
    new_zone.leds_count             = sizeof(thor230_leds) / sizeof(thor230_leds[0]);
    new_zone.leds_min               = new_zone.leds_count;
    new_zone.leds_max               = new_zone.leds_count;
    new_zone.matrix_map.Set(6, 18, (unsigned int *)&matrix_map);
    zones.push_back(new_zone);

    for(unsigned int led_idx = 0; led_idx < new_zone.leds_count; led_idx++)
    {
        led new_led;
        new_led.name                = thor230_leds[led_idx].name;
        new_led.value               = thor230_leds[led_idx].index;
        leds.push_back(new_led);
    }

    SetupColors();
}

void RGBController_GenesisThor230::DeviceUpdateLEDs()
{
    if(modes[active_mode].value != THOR230_MODE_CUSTOM)
    {
        return;
    }

    /*-----------------------------------------------------*\
    | Switch the keyboard to custom mode once, then only    |
    | the per-key table is sent                             |
    \*-----------------------------------------------------*/
    if(!custom_active)
    {
        controller->SetMode(THOR230_MODE_CUSTOM, 0, 0, false, nullptr);
        custom_active = true;
    }

    unsigned char table[THOR230_PERKEY_LEN];
    memset(table, 0x00, sizeof(table));

    for(std::size_t led_idx = 0; led_idx < leds.size(); led_idx++)
    {
        unsigned int key = leds[led_idx].value;

        table[key]                              = RGBGetRValue(colors[led_idx]);
        table[THOR230_PERKEY_SLOTS + key]       = RGBGetGValue(colors[led_idx]);
        table[2 * THOR230_PERKEY_SLOTS + key]   = RGBGetBValue(colors[led_idx]);
    }

    controller->SetPerKey(table);
}

void RGBController_GenesisThor230::DeviceUpdateZoneLEDs(int /*zone*/)
{
    DeviceUpdateLEDs();
}

void RGBController_GenesisThor230::DeviceUpdateSingleLED(int /*led*/)
{
    DeviceUpdateLEDs();
}

void RGBController_GenesisThor230::DeviceUpdateMode()
{
    const mode& m = modes[active_mode];

    if(m.value == THOR230_MODE_CUSTOM)
    {
        custom_active = false;
        DeviceUpdateLEDs();
        return;
    }

    custom_active = false;

    unsigned char   rgb[3]  = { 0, 0, 0 };
    bool            random  = (m.color_mode == MODE_COLORS_RANDOM);
    bool            single  = (m.color_mode == MODE_COLORS_MODE_SPECIFIC) && !m.colors.empty();

    if(single)
    {
        rgb[0] = RGBGetRValue(m.colors[0]);
        rgb[1] = RGBGetGValue(m.colors[0]);
        rgb[2] = RGBGetBValue(m.colors[0]);
    }

    controller->SetMode((unsigned char)m.value, (unsigned char)m.brightness, (unsigned char)m.speed, random, single ? rgb : nullptr);
}
