use crate::RgbColor;

pub const PRESET_COLOR_TABLE: &[(&str, RgbColor)] = &[
    (
        "aliceBlue",
        RgbColor {
            r: 240,
            g: 248,
            b: 255,
        },
    ),
    (
        "antiqueWhite",
        RgbColor {
            r: 250,
            g: 235,
            b: 215,
        },
    ),
    (
        "aqua",
        RgbColor {
            r: 0,
            g: 255,
            b: 255,
        },
    ),
    (
        "aquamarine",
        RgbColor {
            r: 127,
            g: 255,
            b: 212,
        },
    ),
    (
        "azure",
        RgbColor {
            r: 240,
            g: 255,
            b: 255,
        },
    ),
    (
        "beige",
        RgbColor {
            r: 245,
            g: 245,
            b: 220,
        },
    ),
    (
        "bisque",
        RgbColor {
            r: 255,
            g: 228,
            b: 196,
        },
    ),
    ("black", RgbColor { r: 0, g: 0, b: 0 }),
    (
        "blanchedAlmond",
        RgbColor {
            r: 255,
            g: 235,
            b: 205,
        },
    ),
    ("blue", RgbColor { r: 0, g: 0, b: 255 }),
    (
        "blueViolet",
        RgbColor {
            r: 138,
            g: 43,
            b: 226,
        },
    ),
    (
        "brown",
        RgbColor {
            r: 165,
            g: 42,
            b: 42,
        },
    ),
    (
        "burlyWood",
        RgbColor {
            r: 222,
            g: 184,
            b: 135,
        },
    ),
    (
        "cadetBlue",
        RgbColor {
            r: 95,
            g: 158,
            b: 160,
        },
    ),
    (
        "chartreuse",
        RgbColor {
            r: 127,
            g: 255,
            b: 0,
        },
    ),
    (
        "chocolate",
        RgbColor {
            r: 210,
            g: 105,
            b: 30,
        },
    ),
    (
        "coral",
        RgbColor {
            r: 255,
            g: 127,
            b: 80,
        },
    ),
    (
        "cornflowerBlue",
        RgbColor {
            r: 100,
            g: 149,
            b: 237,
        },
    ),
    (
        "cornsilk",
        RgbColor {
            r: 255,
            g: 248,
            b: 220,
        },
    ),
    (
        "crimson",
        RgbColor {
            r: 220,
            g: 20,
            b: 60,
        },
    ),
    (
        "cyan",
        RgbColor {
            r: 0,
            g: 255,
            b: 255,
        },
    ),
    ("darkBlue", RgbColor { r: 0, g: 0, b: 139 }),
    (
        "darkCyan",
        RgbColor {
            r: 0,
            g: 139,
            b: 139,
        },
    ),
    (
        "darkGoldenrod",
        RgbColor {
            r: 184,
            g: 134,
            b: 11,
        },
    ),
    (
        "darkGray",
        RgbColor {
            r: 169,
            g: 169,
            b: 169,
        },
    ),
    ("darkGreen", RgbColor { r: 0, g: 100, b: 0 }),
    (
        "darkGrey",
        RgbColor {
            r: 169,
            g: 169,
            b: 169,
        },
    ),
    (
        "darkKhaki",
        RgbColor {
            r: 189,
            g: 183,
            b: 107,
        },
    ),
    (
        "darkMagenta",
        RgbColor {
            r: 139,
            g: 0,
            b: 139,
        },
    ),
    (
        "darkOliveGreen",
        RgbColor {
            r: 85,
            g: 107,
            b: 47,
        },
    ),
    (
        "darkOrange",
        RgbColor {
            r: 255,
            g: 140,
            b: 0,
        },
    ),
    (
        "darkOrchid",
        RgbColor {
            r: 153,
            g: 50,
            b: 204,
        },
    ),
    ("darkRed", RgbColor { r: 139, g: 0, b: 0 }),
    (
        "darkSalmon",
        RgbColor {
            r: 233,
            g: 150,
            b: 122,
        },
    ),
    (
        "darkSeaGreen",
        RgbColor {
            r: 143,
            g: 188,
            b: 143,
        },
    ),
    (
        "darkSlateBlue",
        RgbColor {
            r: 72,
            g: 61,
            b: 139,
        },
    ),
    (
        "darkSlateGray",
        RgbColor {
            r: 47,
            g: 79,
            b: 79,
        },
    ),
    (
        "darkSlateGrey",
        RgbColor {
            r: 47,
            g: 79,
            b: 79,
        },
    ),
    (
        "darkTurquoise",
        RgbColor {
            r: 0,
            g: 206,
            b: 209,
        },
    ),
    (
        "darkViolet",
        RgbColor {
            r: 148,
            g: 0,
            b: 211,
        },
    ),
    (
        "deepPink",
        RgbColor {
            r: 255,
            g: 20,
            b: 147,
        },
    ),
    (
        "deepSkyBlue",
        RgbColor {
            r: 0,
            g: 191,
            b: 255,
        },
    ),
    (
        "dimGray",
        RgbColor {
            r: 105,
            g: 105,
            b: 105,
        },
    ),
    (
        "dimGrey",
        RgbColor {
            r: 105,
            g: 105,
            b: 105,
        },
    ),
    ("dkBlue", RgbColor { r: 0, g: 0, b: 139 }),
    (
        "dkCyan",
        RgbColor {
            r: 0,
            g: 139,
            b: 139,
        },
    ),
    (
        "dkGoldenrod",
        RgbColor {
            r: 184,
            g: 134,
            b: 11,
        },
    ),
    (
        "dkGray",
        RgbColor {
            r: 169,
            g: 169,
            b: 169,
        },
    ),
    ("dkGreen", RgbColor { r: 0, g: 100, b: 0 }),
    (
        "dkGrey",
        RgbColor {
            r: 169,
            g: 169,
            b: 169,
        },
    ),
    (
        "dkKhaki",
        RgbColor {
            r: 189,
            g: 183,
            b: 107,
        },
    ),
    (
        "dkMagenta",
        RgbColor {
            r: 139,
            g: 0,
            b: 139,
        },
    ),
    (
        "dkOliveGreen",
        RgbColor {
            r: 85,
            g: 107,
            b: 47,
        },
    ),
    (
        "dkOrange",
        RgbColor {
            r: 255,
            g: 140,
            b: 0,
        },
    ),
    (
        "dkOrchid",
        RgbColor {
            r: 153,
            g: 50,
            b: 204,
        },
    ),
    ("dkRed", RgbColor { r: 139, g: 0, b: 0 }),
    (
        "dkSalmon",
        RgbColor {
            r: 233,
            g: 150,
            b: 122,
        },
    ),
    (
        "dkSeaGreen",
        RgbColor {
            r: 143,
            g: 188,
            b: 143,
        },
    ),
    (
        "dkSlateBlue",
        RgbColor {
            r: 72,
            g: 61,
            b: 139,
        },
    ),
    (
        "dkSlateGray",
        RgbColor {
            r: 47,
            g: 79,
            b: 79,
        },
    ),
    (
        "dkSlateGrey",
        RgbColor {
            r: 47,
            g: 79,
            b: 79,
        },
    ),
    (
        "dkTurquoise",
        RgbColor {
            r: 0,
            g: 206,
            b: 209,
        },
    ),
    (
        "dkViolet",
        RgbColor {
            r: 148,
            g: 0,
            b: 211,
        },
    ),
    (
        "dodgerBlue",
        RgbColor {
            r: 30,
            g: 144,
            b: 255,
        },
    ),
    (
        "firebrick",
        RgbColor {
            r: 178,
            g: 34,
            b: 34,
        },
    ),
    (
        "floralWhite",
        RgbColor {
            r: 255,
            g: 250,
            b: 240,
        },
    ),
    (
        "forestGreen",
        RgbColor {
            r: 34,
            g: 139,
            b: 34,
        },
    ),
    (
        "fuchsia",
        RgbColor {
            r: 255,
            g: 0,
            b: 255,
        },
    ),
    (
        "gainsboro",
        RgbColor {
            r: 220,
            g: 220,
            b: 220,
        },
    ),
    (
        "ghostWhite",
        RgbColor {
            r: 248,
            g: 248,
            b: 255,
        },
    ),
    (
        "gold",
        RgbColor {
            r: 255,
            g: 215,
            b: 0,
        },
    ),
    (
        "goldenrod",
        RgbColor {
            r: 218,
            g: 165,
            b: 32,
        },
    ),
    (
        "gray",
        RgbColor {
            r: 128,
            g: 128,
            b: 128,
        },
    ),
    ("green", RgbColor { r: 0, g: 128, b: 0 }),
    (
        "greenYellow",
        RgbColor {
            r: 173,
            g: 255,
            b: 47,
        },
    ),
    (
        "grey",
        RgbColor {
            r: 128,
            g: 128,
            b: 128,
        },
    ),
    (
        "honeydew",
        RgbColor {
            r: 240,
            g: 255,
            b: 240,
        },
    ),
    (
        "hotPink",
        RgbColor {
            r: 255,
            g: 105,
            b: 180,
        },
    ),
    (
        "indianRed",
        RgbColor {
            r: 205,
            g: 92,
            b: 92,
        },
    ),
    (
        "indigo",
        RgbColor {
            r: 75,
            g: 0,
            b: 130,
        },
    ),
    (
        "ivory",
        RgbColor {
            r: 255,
            g: 255,
            b: 240,
        },
    ),
    (
        "khaki",
        RgbColor {
            r: 240,
            g: 230,
            b: 140,
        },
    ),
    (
        "lavender",
        RgbColor {
            r: 230,
            g: 230,
            b: 250,
        },
    ),
    (
        "lavenderBlush",
        RgbColor {
            r: 255,
            g: 240,
            b: 245,
        },
    ),
    (
        "lawnGreen",
        RgbColor {
            r: 124,
            g: 252,
            b: 0,
        },
    ),
    (
        "lemonChiffon",
        RgbColor {
            r: 255,
            g: 250,
            b: 205,
        },
    ),
    (
        "lightBlue",
        RgbColor {
            r: 173,
            g: 216,
            b: 230,
        },
    ),
    (
        "lightCoral",
        RgbColor {
            r: 240,
            g: 128,
            b: 128,
        },
    ),
    (
        "lightCyan",
        RgbColor {
            r: 224,
            g: 255,
            b: 255,
        },
    ),
    (
        "lightGoldenrodYellow",
        RgbColor {
            r: 250,
            g: 250,
            b: 210,
        },
    ),
    (
        "lightGray",
        RgbColor {
            r: 211,
            g: 211,
            b: 211,
        },
    ),
    (
        "lightGreen",
        RgbColor {
            r: 144,
            g: 238,
            b: 144,
        },
    ),
    (
        "lightGrey",
        RgbColor {
            r: 211,
            g: 211,
            b: 211,
        },
    ),
    (
        "lightPink",
        RgbColor {
            r: 255,
            g: 182,
            b: 193,
        },
    ),
    (
        "lightSalmon",
        RgbColor {
            r: 255,
            g: 160,
            b: 122,
        },
    ),
    (
        "lightSeaGreen",
        RgbColor {
            r: 32,
            g: 178,
            b: 170,
        },
    ),
    (
        "lightSkyBlue",
        RgbColor {
            r: 135,
            g: 206,
            b: 250,
        },
    ),
    (
        "lightSlateGray",
        RgbColor {
            r: 119,
            g: 136,
            b: 153,
        },
    ),
    (
        "lightSlateGrey",
        RgbColor {
            r: 119,
            g: 136,
            b: 153,
        },
    ),
    (
        "lightSteelBlue",
        RgbColor {
            r: 176,
            g: 196,
            b: 222,
        },
    ),
    (
        "lightYellow",
        RgbColor {
            r: 255,
            g: 255,
            b: 224,
        },
    ),
    ("lime", RgbColor { r: 0, g: 255, b: 0 }),
    (
        "limeGreen",
        RgbColor {
            r: 50,
            g: 205,
            b: 50,
        },
    ),
    (
        "linen",
        RgbColor {
            r: 250,
            g: 240,
            b: 230,
        },
    ),
    (
        "ltBlue",
        RgbColor {
            r: 173,
            g: 216,
            b: 230,
        },
    ),
    (
        "ltCoral",
        RgbColor {
            r: 240,
            g: 128,
            b: 128,
        },
    ),
    (
        "ltCyan",
        RgbColor {
            r: 224,
            g: 255,
            b: 255,
        },
    ),
    (
        "ltGoldenrodYellow",
        RgbColor {
            r: 250,
            g: 250,
            b: 210,
        },
    ),
    (
        "ltGray",
        RgbColor {
            r: 211,
            g: 211,
            b: 211,
        },
    ),
    (
        "ltGreen",
        RgbColor {
            r: 144,
            g: 238,
            b: 144,
        },
    ),
    (
        "ltGrey",
        RgbColor {
            r: 211,
            g: 211,
            b: 211,
        },
    ),
    (
        "ltPink",
        RgbColor {
            r: 255,
            g: 182,
            b: 193,
        },
    ),
    (
        "ltSalmon",
        RgbColor {
            r: 255,
            g: 160,
            b: 122,
        },
    ),
    (
        "ltSeaGreen",
        RgbColor {
            r: 32,
            g: 178,
            b: 170,
        },
    ),
    (
        "ltSkyBlue",
        RgbColor {
            r: 135,
            g: 206,
            b: 250,
        },
    ),
    (
        "ltSlateGray",
        RgbColor {
            r: 119,
            g: 136,
            b: 153,
        },
    ),
    (
        "ltSlateGrey",
        RgbColor {
            r: 119,
            g: 136,
            b: 153,
        },
    ),
    (
        "ltSteelBlue",
        RgbColor {
            r: 176,
            g: 196,
            b: 222,
        },
    ),
    (
        "ltYellow",
        RgbColor {
            r: 255,
            g: 255,
            b: 224,
        },
    ),
    (
        "magenta",
        RgbColor {
            r: 255,
            g: 0,
            b: 255,
        },
    ),
    ("maroon", RgbColor { r: 128, g: 0, b: 0 }),
    (
        "medAquamarine",
        RgbColor {
            r: 102,
            g: 205,
            b: 170,
        },
    ),
    ("medBlue", RgbColor { r: 0, g: 0, b: 205 }),
    (
        "medOrchid",
        RgbColor {
            r: 186,
            g: 85,
            b: 211,
        },
    ),
    (
        "medPurple",
        RgbColor {
            r: 147,
            g: 112,
            b: 219,
        },
    ),
    (
        "medSeaGreen",
        RgbColor {
            r: 60,
            g: 179,
            b: 113,
        },
    ),
    (
        "medSlateBlue",
        RgbColor {
            r: 123,
            g: 104,
            b: 238,
        },
    ),
    (
        "medSpringGreen",
        RgbColor {
            r: 0,
            g: 250,
            b: 154,
        },
    ),
    (
        "medTurquoise",
        RgbColor {
            r: 72,
            g: 209,
            b: 204,
        },
    ),
    (
        "medVioletRed",
        RgbColor {
            r: 199,
            g: 21,
            b: 133,
        },
    ),
    (
        "mediumAquamarine",
        RgbColor {
            r: 102,
            g: 205,
            b: 170,
        },
    ),
    ("mediumBlue", RgbColor { r: 0, g: 0, b: 205 }),
    (
        "mediumOrchid",
        RgbColor {
            r: 186,
            g: 85,
            b: 211,
        },
    ),
    (
        "mediumPurple",
        RgbColor {
            r: 147,
            g: 112,
            b: 219,
        },
    ),
    (
        "mediumSeaGreen",
        RgbColor {
            r: 60,
            g: 179,
            b: 113,
        },
    ),
    (
        "mediumSlateBlue",
        RgbColor {
            r: 123,
            g: 104,
            b: 238,
        },
    ),
    (
        "mediumSpringGreen",
        RgbColor {
            r: 0,
            g: 250,
            b: 154,
        },
    ),
    (
        "mediumTurquoise",
        RgbColor {
            r: 72,
            g: 209,
            b: 204,
        },
    ),
    (
        "mediumVioletRed",
        RgbColor {
            r: 199,
            g: 21,
            b: 133,
        },
    ),
    (
        "midnightBlue",
        RgbColor {
            r: 25,
            g: 25,
            b: 112,
        },
    ),
    (
        "mintCream",
        RgbColor {
            r: 245,
            g: 255,
            b: 250,
        },
    ),
    (
        "mistyRose",
        RgbColor {
            r: 255,
            g: 228,
            b: 225,
        },
    ),
    (
        "moccasin",
        RgbColor {
            r: 255,
            g: 228,
            b: 181,
        },
    ),
    (
        "navajoWhite",
        RgbColor {
            r: 255,
            g: 222,
            b: 173,
        },
    ),
    ("navy", RgbColor { r: 0, g: 0, b: 128 }),
    (
        "oldLace",
        RgbColor {
            r: 253,
            g: 245,
            b: 230,
        },
    ),
    (
        "olive",
        RgbColor {
            r: 128,
            g: 128,
            b: 0,
        },
    ),
    (
        "oliveDrab",
        RgbColor {
            r: 107,
            g: 142,
            b: 35,
        },
    ),
    (
        "orange",
        RgbColor {
            r: 255,
            g: 165,
            b: 0,
        },
    ),
    (
        "orangeRed",
        RgbColor {
            r: 255,
            g: 69,
            b: 0,
        },
    ),
    (
        "orchid",
        RgbColor {
            r: 218,
            g: 112,
            b: 214,
        },
    ),
    (
        "paleGoldenrod",
        RgbColor {
            r: 238,
            g: 232,
            b: 170,
        },
    ),
    (
        "paleGreen",
        RgbColor {
            r: 152,
            g: 251,
            b: 152,
        },
    ),
    (
        "paleTurquoise",
        RgbColor {
            r: 175,
            g: 238,
            b: 238,
        },
    ),
    (
        "paleVioletRed",
        RgbColor {
            r: 219,
            g: 112,
            b: 147,
        },
    ),
    (
        "papayaWhip",
        RgbColor {
            r: 255,
            g: 239,
            b: 213,
        },
    ),
    (
        "peachPuff",
        RgbColor {
            r: 255,
            g: 218,
            b: 185,
        },
    ),
    (
        "peru",
        RgbColor {
            r: 205,
            g: 133,
            b: 63,
        },
    ),
    (
        "pink",
        RgbColor {
            r: 255,
            g: 192,
            b: 203,
        },
    ),
    (
        "plum",
        RgbColor {
            r: 221,
            g: 160,
            b: 221,
        },
    ),
    (
        "powderBlue",
        RgbColor {
            r: 176,
            g: 224,
            b: 230,
        },
    ),
    (
        "purple",
        RgbColor {
            r: 128,
            g: 0,
            b: 128,
        },
    ),
    ("red", RgbColor { r: 255, g: 0, b: 0 }),
    (
        "rosyBrown",
        RgbColor {
            r: 188,
            g: 143,
            b: 143,
        },
    ),
    (
        "royalBlue",
        RgbColor {
            r: 65,
            g: 105,
            b: 225,
        },
    ),
    (
        "saddleBrown",
        RgbColor {
            r: 139,
            g: 69,
            b: 19,
        },
    ),
    (
        "salmon",
        RgbColor {
            r: 250,
            g: 128,
            b: 114,
        },
    ),
    (
        "sandyBrown",
        RgbColor {
            r: 244,
            g: 164,
            b: 96,
        },
    ),
    (
        "seaGreen",
        RgbColor {
            r: 46,
            g: 139,
            b: 87,
        },
    ),
    (
        "seaShell",
        RgbColor {
            r: 255,
            g: 245,
            b: 238,
        },
    ),
    (
        "sienna",
        RgbColor {
            r: 160,
            g: 82,
            b: 45,
        },
    ),
    (
        "silver",
        RgbColor {
            r: 192,
            g: 192,
            b: 192,
        },
    ),
    (
        "skyBlue",
        RgbColor {
            r: 135,
            g: 206,
            b: 235,
        },
    ),
    (
        "slateBlue",
        RgbColor {
            r: 106,
            g: 90,
            b: 205,
        },
    ),
    (
        "slateGray",
        RgbColor {
            r: 112,
            g: 128,
            b: 144,
        },
    ),
    (
        "slateGrey",
        RgbColor {
            r: 112,
            g: 128,
            b: 144,
        },
    ),
    (
        "snow",
        RgbColor {
            r: 255,
            g: 250,
            b: 250,
        },
    ),
    (
        "springGreen",
        RgbColor {
            r: 0,
            g: 255,
            b: 127,
        },
    ),
    (
        "steelBlue",
        RgbColor {
            r: 70,
            g: 130,
            b: 180,
        },
    ),
    (
        "tan",
        RgbColor {
            r: 210,
            g: 180,
            b: 140,
        },
    ),
    (
        "teal",
        RgbColor {
            r: 0,
            g: 128,
            b: 128,
        },
    ),
    (
        "thistle",
        RgbColor {
            r: 216,
            g: 191,
            b: 216,
        },
    ),
    (
        "tomato",
        RgbColor {
            r: 255,
            g: 99,
            b: 71,
        },
    ),
    (
        "turquoise",
        RgbColor {
            r: 64,
            g: 224,
            b: 208,
        },
    ),
    (
        "violet",
        RgbColor {
            r: 238,
            g: 130,
            b: 238,
        },
    ),
    (
        "wheat",
        RgbColor {
            r: 245,
            g: 222,
            b: 179,
        },
    ),
    (
        "white",
        RgbColor {
            r: 255,
            g: 255,
            b: 255,
        },
    ),
    (
        "whiteSmoke",
        RgbColor {
            r: 245,
            g: 245,
            b: 245,
        },
    ),
    (
        "yellow",
        RgbColor {
            r: 255,
            g: 255,
            b: 0,
        },
    ),
    (
        "yellowGreen",
        RgbColor {
            r: 154,
            g: 205,
            b: 50,
        },
    ),
];

pub fn lookup_preset_color(name: &str) -> Option<RgbColor> {
    let trimmed = name.trim();
    if let Ok(idx) = PRESET_COLOR_TABLE.binary_search_by_key(&trimmed, |&(k, _)| k) {
        return Some(PRESET_COLOR_TABLE[idx].1);
    }
    PRESET_COLOR_TABLE
        .iter()
        .find(|&&(k, _)| k.eq_ignore_ascii_case(trimmed))
        .map(|&(_, c)| c)
}

pub const SYSTEM_COLOR_DEFAULTS: &[(&str, RgbColor)] = &[
    (
        "3dDkShadow",
        RgbColor {
            r: 105,
            g: 105,
            b: 105,
        },
    ),
    (
        "3dLight",
        RgbColor {
            r: 227,
            g: 227,
            b: 227,
        },
    ),
    (
        "activeBorder",
        RgbColor {
            r: 180,
            g: 180,
            b: 180,
        },
    ),
    (
        "activeCaption",
        RgbColor {
            r: 153,
            g: 180,
            b: 209,
        },
    ),
    (
        "appWorkspace",
        RgbColor {
            r: 171,
            g: 171,
            b: 171,
        },
    ),
    ("background", RgbColor { r: 0, g: 0, b: 0 }),
    (
        "btnFace",
        RgbColor {
            r: 240,
            g: 240,
            b: 240,
        },
    ),
    (
        "btnHighlight",
        RgbColor {
            r: 255,
            g: 255,
            b: 255,
        },
    ),
    (
        "btnShadow",
        RgbColor {
            r: 160,
            g: 160,
            b: 160,
        },
    ),
    ("btnText", RgbColor { r: 0, g: 0, b: 0 }),
    ("captionText", RgbColor { r: 0, g: 0, b: 0 }),
    (
        "gradientActiveCaption",
        RgbColor {
            r: 185,
            g: 209,
            b: 234,
        },
    ),
    (
        "gradientInactiveCaption",
        RgbColor {
            r: 215,
            g: 228,
            b: 242,
        },
    ),
    (
        "grayText",
        RgbColor {
            r: 109,
            g: 109,
            b: 109,
        },
    ),
    (
        "highlight",
        RgbColor {
            r: 0,
            g: 120,
            b: 215,
        },
    ),
    (
        "highlightText",
        RgbColor {
            r: 255,
            g: 255,
            b: 255,
        },
    ),
    (
        "hotLight",
        RgbColor {
            r: 0,
            g: 102,
            b: 204,
        },
    ),
    (
        "inactiveBorder",
        RgbColor {
            r: 244,
            g: 247,
            b: 252,
        },
    ),
    (
        "inactiveCaption",
        RgbColor {
            r: 191,
            g: 205,
            b: 219,
        },
    ),
    ("inactiveCaptionText", RgbColor { r: 0, g: 0, b: 0 }),
    (
        "infoBk",
        RgbColor {
            r: 255,
            g: 255,
            b: 225,
        },
    ),
    ("infoText", RgbColor { r: 0, g: 0, b: 0 }),
    (
        "menu",
        RgbColor {
            r: 240,
            g: 240,
            b: 240,
        },
    ),
    (
        "menuBar",
        RgbColor {
            r: 240,
            g: 240,
            b: 240,
        },
    ),
    (
        "menuHighlight",
        RgbColor {
            r: 0,
            g: 120,
            b: 215,
        },
    ),
    ("menuText", RgbColor { r: 0, g: 0, b: 0 }),
    (
        "scrollBar",
        RgbColor {
            r: 200,
            g: 200,
            b: 200,
        },
    ),
    (
        "window",
        RgbColor {
            r: 255,
            g: 255,
            b: 255,
        },
    ),
    (
        "windowFrame",
        RgbColor {
            r: 100,
            g: 100,
            b: 100,
        },
    ),
    ("windowText", RgbColor { r: 0, g: 0, b: 0 }),
];

pub fn lookup_system_color(name: &str) -> Option<RgbColor> {
    let trimmed = name.trim();
    if let Ok(idx) = SYSTEM_COLOR_DEFAULTS.binary_search_by_key(&trimmed, |&(k, _)| k) {
        return Some(SYSTEM_COLOR_DEFAULTS[idx].1);
    }
    SYSTEM_COLOR_DEFAULTS
        .iter()
        .find(|&&(k, _)| k.eq_ignore_ascii_case(trimmed))
        .map(|&(_, c)| c)
}
