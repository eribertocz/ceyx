"""The color science of the check `palette` (DSG-3.5): standard library only.

sRGB and linear RGB both ways; the contrast ratio of WCAG 2.2; the APCA lightness contrast
(APCA-W3 0.0.98G-4g, from the working draft of WCAG 3); OKLab (Ottosson 2020) both ways; the
simulations of protan, deutan and tritan vision of Machado, Oliveira and Fernandes (2009),
applied in linear RGB and clipped to [0, 1] (DSG-3.2); the gamut mapping of CSS Color 4, as
DSG-2.5 uses it; and the outline step of DSG-3.6. Colors are `#rrggbb` texts.
"""
import math

# Normal vision, as a vision (kind, severity) names it.
NORMAL = ("normal", None)

# Machado, Oliveira and Fernandes (2009), in linear RGB, by vision and severity.
SIMULATIONS = {
    ("protan", 1.0): ((0.152286, 1.052583, -0.204868), (0.114503, 0.786281, 0.099216),
                      (-0.003882, -0.048116, 1.051998)),
    ("deutan", 1.0): ((0.367322, 0.860646, -0.227968), (0.280085, 0.672501, 0.047413),
                      (-0.011820, 0.042940, 0.968881)),
    ("tritan", 1.0): ((1.255528, -0.076749, -0.178779), (-0.078411, 0.930809, 0.147602),
                      (0.004733, 0.691367, 0.303900)),
    ("protan", 0.6): ((0.385450, 0.769005, -0.154455), (0.100526, 0.829802, 0.069673),
                      (-0.007442, -0.022190, 1.029632)),
    ("deutan", 0.6): ((0.498864, 0.674741, -0.173604), (0.205199, 0.754872, 0.039929),
                      (-0.011131, 0.030969, 0.980162)),
    ("tritan", 0.6): ((1.104996, -0.046633, -0.058363), (-0.032137, 0.971635, 0.060503),
                      (0.001336, 0.317922, 0.680742)),
}

# OKLab (Ottosson 2020): linear RGB to cone responses to OKLab, and back.
LMS_FROM_LINEAR = ((0.4122214708, 0.5363325363, 0.0514459929),
                   (0.2119034982, 0.6806995451, 0.1073969566),
                   (0.0883024619, 0.2817188376, 0.6299787005))
LAB_FROM_LMS = ((0.2104542553, 0.7936177850, -0.0040720468),
                (1.9779984951, -2.4285922050, 0.4505937099),
                (0.0259040371, 0.7827717662, -0.8086757660))
LMS_FROM_LAB = ((1.0, 0.3963377774, 0.2158037573),
                (1.0, -0.1055613458, -0.0638541728),
                (1.0, -0.0894841775, -1.2914855480))
LINEAR_FROM_LMS = ((4.0767416621, -3.3077115913, 0.2309699292),
                   (-1.2684380046, 2.6097574011, -0.3413193965),
                   (-0.0041960863, -0.7034186147, 1.7076147010))

# The gamut mapping of CSS Color 4 (DSG-2.5) and the step of lightness of DSG-3.6.
JUST_NOTICEABLE, SEARCH_TOLERANCE, LIGHTNESS_STEP = 0.02, 0.0001, 0.005


def channels(hex_color):
    """Return the three sRGB channels of `#rrggbb`, each from 0 to 1."""
    return tuple(int(hex_color[index:index + 2], 16) / 255 for index in (1, 3, 5))


def linear(channel):
    """Return the linear value of an sRGB channel."""
    if channel <= 0.04045:
        return channel / 12.92
    return ((channel + 0.055) / 1.055) ** 2.4


def luminance(hex_color):
    """Return the relative luminance of WCAG 2.2."""
    red, green, blue = (linear(channel) for channel in channels(hex_color))
    return 0.2126 * red + 0.7152 * green + 0.0722 * blue


def contrast(first, second):
    """Return the contrast ratio of WCAG 2.2 of two colors."""
    darker, lighter = sorted((luminance(first), luminance(second)))
    return (lighter + 0.05) / (darker + 0.05)


def apca_luminance(hex_color):
    """Return the screen luminance of APCA, with its soft clamp of black."""
    red, green, blue = (channel ** 2.4 for channel in channels(hex_color))
    value = 0.2126729 * red + 0.7151522 * green + 0.0721750 * blue
    return value + (0.022 - value) ** 1.414 if value < 0.022 else value


def apca(foreground, background):
    """Return the APCA lightness contrast Lc of text `foreground` on `background`."""
    text, ground = apca_luminance(foreground), apca_luminance(background)
    if abs(ground - text) < 0.0005:
        return 0.0
    if ground > text:
        contrast_value = (ground ** 0.56 - text ** 0.57) * 1.14
        return 0.0 if contrast_value < 0.1 else (contrast_value - 0.027) * 100
    contrast_value = (ground ** 0.65 - text ** 0.62) * 1.14
    return 0.0 if contrast_value > -0.1 else (contrast_value + 0.027) * 100


def multiply(matrix, vector):
    """Return the product of a 3 x 3 matrix and a vector of three."""
    return [sum(weight * value for weight, value in zip(row, vector)) for row in matrix]


def oklab(linear_rgb):
    """Return the OKLab coordinates of a color given in linear RGB."""
    cones = multiply(LMS_FROM_LINEAR, linear_rgb)
    return multiply(LAB_FROM_LMS, [math.copysign(abs(cone) ** (1 / 3), cone) for cone in cones])


def encoded(channel):
    """Return the sRGB channel of a linear value, its sign kept outside [0, 1]."""
    size = abs(channel)
    value = size * 12.92 if size <= 0.0031308 else 1.055 * size ** (1 / 2.4) - 0.055
    return math.copysign(value, channel)


def srgb_of(lab):
    """Return the sRGB channels, not clipped, of OKLab coordinates."""
    cones = [cone ** 3 for cone in multiply(LMS_FROM_LAB, lab)]
    return [encoded(channel) for channel in multiply(LINEAR_FROM_LMS, cones)]


def clipped_gap(lab):
    """Return the color `lab` clipped to sRGB, and its OKLab distance from `lab`."""
    clipped = [min(1.0, max(0.0, channel)) for channel in srgb_of(lab)]
    return clipped, math.dist(oklab([linear(channel) for channel in clipped]), lab)


def oklab_at(lightness, chroma, hue):
    """Return the OKLab coordinates of an OKLCH color, its hue in radians."""
    return (lightness, chroma * math.cos(hue), chroma * math.sin(hue))


def in_gamut(lab):
    """Return whether OKLab coordinates are inside sRGB."""
    return all(0 <= channel <= 1 for channel in srgb_of(lab))


def gamut_mapped(lightness, chroma, hue):
    """Return the sRGB channels of an OKLCH color, by the gamut mapping of CSS Color 4."""
    if lightness >= 1 or lightness <= 0:
        return [1.0 if lightness >= 1 else 0.0] * 3
    if in_gamut(oklab_at(lightness, chroma, hue)):
        return srgb_of(oklab_at(lightness, chroma, hue))
    clipped, gap = clipped_gap(oklab_at(lightness, chroma, hue))
    if gap < JUST_NOTICEABLE:
        return clipped
    low, high, low_in_gamut = 0.0, chroma, True
    while high - low > SEARCH_TOLERANCE:
        middle = (low + high) / 2
        if low_in_gamut and in_gamut(oklab_at(lightness, middle, hue)):
            low = middle
            continue
        clipped, gap = clipped_gap(oklab_at(lightness, middle, hue))
        if gap >= JUST_NOTICEABLE:
            high = middle
        elif JUST_NOTICEABLE - gap < SEARCH_TOLERANCE:
            return clipped
        else:
            low, low_in_gamut = middle, False
    return clipped


def derived_step(fill, surface, least, dark):
    """Return the outline step DSG-3.6 derives for `fill` on `surface`, or None without one.

    The OKLCH lightness of the fill is lowered by 0.005 at a time (raised, when `dark`), the
    color brought inside sRGB by the gamut mapping of CSS Color 4 and each channel rounded to
    the nearest of its 256 levels, until the contrast on `surface` is at least `least`.
    """
    lightness, a_axis, b_axis = seen(fill, NORMAL)
    chroma, hue = math.hypot(a_axis, b_axis), math.atan2(b_axis, a_axis)
    for count in range(1, 201):
        moved = lightness + (LIGHTNESS_STEP if dark else -LIGHTNESS_STEP) * count
        rgb = gamut_mapped(moved, chroma, hue)
        step = "#" + "".join(f"{round(channel * 255):02x}" for channel in rgb)
        if contrast(step, surface) >= least:
            return step
    return None


def seen(hex_color, vision):
    """Return the OKLab coordinates of `hex_color` as `vision` (kind, severity) sees it."""
    values = [linear(channel) for channel in channels(hex_color)]
    if vision != NORMAL:
        values = [min(1.0, max(0.0, value)) for value in multiply(SIMULATIONS[vision], values)]
    return oklab(values)


def distance(first, second, vision=NORMAL):
    """Return the OKLab distance (x 100) of two colors as `vision` sees them."""
    return 100 * math.dist(seen(first, vision), seen(second, vision))
