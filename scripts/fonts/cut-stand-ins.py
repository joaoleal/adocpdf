"""Cuts the stand-ins for Helvetica, Times and Courier out of Liberation.

A PDF may name the fourteen fonts every reader has without holding them, and
Asciidoctor PDF does so for these three. The layout engine cannot: it sets
only text whose font it holds. Liberation Sans, Serif and Mono have the
widths of those fonts, so they stand in, cut down to the characters the
reference can print in them, Windows-1252's 218.

A cut font is a modified one, and the Open Font License reserves the names
Liberation, Arimo, Tinos and Cousine: so each file is renamed, and its
copyright points at the licence that ships beside it, LICENSE-stand-ins,, which keeps the
original notice.

Usage, with fontTools 4.60.1 on the path:

    python3 scripts/fonts/cut-stand-ins.py \
        /usr/share/fonts/truetype/liberation crates/adocpdf-theme/assets/fonts

The faces read are those of Debian's fonts-liberation 1:2.1.5.
"""

import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

FAMILIES = {
    "Sans": "Adocpdf Sans",
    "Serif": "Adocpdf Serif",
    "Mono": "Adocpdf Mono",
}
STYLES = {
    "Regular": ("regular", "Regular"),
    "Bold": ("bold", "Bold"),
    "Italic": ("italic", "Italic"),
    "BoldItalic": ("bold_italic", "Bold Italic"),
}
COPYRIGHT = "Modified under the SIL Open Font License 1.1: see LICENSE-stand-ins beside this file."


def windows_1252():
    """Every character Windows-1252 has a byte for, but the controls."""
    letters = []
    for byte in range(0x20, 0x100):
        if byte == 0x7F:
            continue
        try:
            letters.append(ord(bytes([byte]).decode("cp1252")))
        except UnicodeDecodeError:
            continue
    return letters


def cut(source, target, family, style):
    font = TTFont(source)
    if "FFTM" in font:
        del font["FFTM"]
    options = subset.Options()
    options.layout_features = ["kern"]
    options.legacy_kern = True
    options.hinting = False
    options.name_IDs = []
    options.notdef_outline = True
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=windows_1252())
    subsetter.subset(font)

    name = font["name"]
    name.names = []
    full = f"{family} {style}" if style != "Regular" else family
    postscript = f"{family.replace(' ', '')}-{style.replace(' ', '')}"
    for number, text in [
        (0, COPYRIGHT),
        (1, family if style in ("Regular", "Bold", "Italic", "Bold Italic") else full),
        (2, style),
        (3, postscript),
        (4, full),
        (6, postscript),
    ]:
        name.setName(text, number, 3, 1, 0x409)
        name.setName(text, number, 1, 0, 0)
    font["OS/2"].achVendID = "NONE"
    font.save(target)


def main():
    source, target = Path(sys.argv[1]), Path(sys.argv[2])
    for kind, family in FAMILIES.items():
        for style, (file_style, written) in STYLES.items():
            cut(
                source / f"Liberation{kind}-{style}.ttf",
                target / f"adocpdf-{kind.lower()}-{file_style}.ttf",
                family,
                written,
            )


if __name__ == "__main__":
    main()
