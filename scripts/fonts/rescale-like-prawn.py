"""Gives the fonts Asciidoctor PDF ships the widths Prawn measures them by.

Prawn takes each glyph's advance as `Integer(advance * 1000.0 / units)`, a
whole thousandth of an em, cut down; the layout engine takes the advance
itself. A line the reference fills to within half a point can then lose its
last word here. So each face is drawn again on a grid that holds
thousandths exactly (see prawn_grid.py), and given the advance, ascender,
descender and line gap Prawn makes of it. Kerning is scaled and rounded to
the new grid; both of Noto's subtables are kept, though Prawn reads only the
first, because the user chose the font's kerning where the reference loses
it. The pairs Prawn does not read are written beside the metrics
prawn-metrics.sh writes, for the tests:
`crates/adocpdf-theme/reference/prawn-metrics/<font>.unread.txt`.

A face already at 1,000 units per em holds Prawn's advances and kerning as
it is, and keeps its grid. M+ says one thing of how far it reaches in OS/2,
which Prawn reads, and another in `hhea`, which the layout engine reads; it
is made to say Prawn's in both.

Usage, with fontTools 4.60.1 on the path, and GEM-FONTS-DIR filled by
`scripts/fonts/gem-fonts.sh`:

    python3 scripts/fonts/rescale-like-prawn.py GEM-FONTS-DIR crates/adocpdf-theme
"""

import hashlib
import io
import sys
from pathlib import Path

# The helper beside this script; no bytecode is left beside it.
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from fontTools.ttLib import TTFont  # noqa: E402

from prawn_grid import COARSE, prawn_thousandths, regrid  # noqa: E402

# Asciidoctor PDF 2.3.24's `data/fonts`, by SHA-256.
PINNED = {
    "notoserif-regular-subset.ttf": "28206d9f1a6861ca5bfa0ed9317bd46a06777400aa54bb4d99befea11b06019b",
    "notoserif-bold-subset.ttf": "5acc682a251eafc5501101cb557984479dd6170e5f99c326705d8041d267a10b",
    "notoserif-italic-subset.ttf": "b99f0324be62a765e030da76002bacc1f9a15a15c0caa47ece9570cf8a04cf06",
    "notoserif-bold_italic-subset.ttf": "613c3608cda0ec5a47583d856ade12ed4de5a711ab41f3eb75b93c6896b29dbd",
    "notosans-regular-subset.ttf": "55377c9d8fd661e74033364d7784130d47439ff71e5f64238baa132cff0716ff",
    "notosans-bold-subset.ttf": "99cc014e7fdb813ae92550bcb423d24228313e14312a340a252f6c36da18c650",
    "notosans-italic-subset.ttf": "379127e1064dad5374b7039561685e8a80df02ba53d6d57eaac857bb4db559dd",
    "notosans-bold_italic-subset.ttf": "a0e1f1ee3b14d9561f4452077cc308c52020308e1f3ae418ababa6ce9879aa2c",
    "notoemoji-subset.ttf": "6303972b57bfd803cf77a163ed8bd6eba091ef0d7efea77fc246d4c14f185997",
    "mplus1mn-regular-subset.ttf": "92e42a867ad2c86d2d2a9faf0352346330199a0d6fa93ba509c0a12774409652",
    "mplus1mn-bold-subset.ttf": "36da52dcd286bac0972abf24c3f91750168eb6ea063f0de546af6e9250fe4261",
    "mplus1mn-italic-subset.ttf": "33f77d5952ade30a66cc0de055bad95176fb3ca1553ec58811dfc977bf499ae4",
    "mplus1mn-bold_italic-subset.ttf": "dad41e030d4d31565d44faeaf8d0713af373cb65bbf1bbae7618e65a2e2088bf",
    "mplus1p-regular-fallback.ttf": "9082f06fa8ed53f94a04f5ea63362d476e380c7b710b5a5e33fd64c1358459cd",
}


def read(path):
    data = path.read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    if digest != PINNED[path.name]:
        raise SystemExit(f"{path}: SHA-256 {digest}, not the pinned {PINNED[path.name]}")
    return data


def prawns(font):
    """Prawn's advance of each glyph, and its ascender, descender and line
    gap, in thousandths, as ttfunk reads them: from OS/2 where it is not
    zero there, else from `hhea`."""
    em = font["head"].unitsPerEm
    advances = {
        name: prawn_thousandths(advance, em) for name, (advance, _) in font["hmtx"].metrics.items()
    }
    hhea, os2 = font["hhea"], font["OS/2"]
    reach = [
        prawn_thousandths(typo or plain, em)
        for typo, plain in (
            (os2.sTypoAscender, hhea.ascent),
            (os2.sTypoDescender, hhea.descent),
            (os2.sTypoLineGap, hhea.lineGap),
        )
    ]
    return advances, reach


def unread(font):
    """The pairs of every `kern` subtable after the first, by code point, in
    the font's own units: what Prawn does not read."""
    if "kern" not in font:
        return []
    cmap = font.getBestCmap()
    lowest = {}
    for code in sorted(cmap):
        lowest.setdefault(cmap[code], code)
    lines = []
    for index, table in enumerate(font["kern"].kernTables[1:], start=2):
        by_left = {}
        for (left, right), amount in table.kernTable.items():
            if left in lowest and right in lowest:
                by_left.setdefault(lowest[left], []).append((lowest[right], amount))
        for left in sorted(by_left):
            pairs = " ".join(f"{right}:{amount}" for right, amount in sorted(by_left[left]))
            lines.append(f"kern {index} {left} {pairs}")
    return lines


def rescale(data, label):
    font = TTFont(io.BytesIO(data), recalcTimestamp=False)
    advances, (ascender, descender, gap) = prawns(font)
    pairs = unread(font)
    if font["head"].unitsPerEm == COARSE:
        # Every advance is already a whole thousandth, and every pair a
        # whole unit: the grid stays.
        units = COARSE
    else:
        font, units = regrid(font, label)
    step = units // 1000
    metrics = font["hmtx"].metrics
    for name, (_, lsb) in metrics.items():
        metrics[name] = (advances[name] * step, lsb)
    # Where the font says something else in another table, as M+ does in
    # `hhea`, the engine would read that.
    hhea, os2 = font["hhea"], font["OS/2"]
    hhea.ascent, hhea.descent, hhea.lineGap = ascender * step, descender * step, gap * step
    os2.sTypoAscender, os2.sTypoDescender, os2.sTypoLineGap = ascender * step, descender * step, gap * step
    os2.usWinAscent, os2.usWinDescent = ascender * step, -descender * step
    out = io.BytesIO()
    font.save(out)
    return out.getvalue(), pairs


def main():
    source, crate = Path(sys.argv[1]), Path(sys.argv[2])
    fonts = crate / "assets" / "fonts"
    metrics = crate / "reference" / "prawn-metrics"
    for name in sorted(PINNED):
        data, pairs = rescale(read(source / name), name)
        (fonts / name).write_bytes(data)
        stem = name.removesuffix(".ttf")
        listed = metrics / f"{stem}.unread.txt"
        if pairs:
            listed.write_text("\n".join(pairs) + "\n")
        elif listed.exists():
            listed.unlink()


if __name__ == "__main__":
    main()
