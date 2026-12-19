"""Makes the stand-ins for Helvetica, Times and Courier out of Liberation.

A PDF may name the fourteen fonts every reader has without holding them, and
Asciidoctor PDF does so for these three. The layout engine cannot: it sets
only text whose font it holds. Liberation Sans, Serif and Mono have the
widths of those fonts, so they stand in, whole: every glyph Liberation has,
Greek, Cyrillic and Hebrew included, and every layout feature but its own
kerning, so that accents are composed and placed. Only the hinting goes,
which the layout engine does not read.

Liberation has the widths of Arial and Times New Roman, which are those of
Helvetica and Times for all but a few of these characters, found among the
macron, the plus-minus, the micro sign, the middle dot and the division sign.
Each of those is given the width Adobe's metrics give it, its outline narrowed
to fit or centred in the wider room, so that a line breaks where the reference
breaks it. The widths are written to
`crates/adocpdf-theme/reference/stand-in-widths.txt`, which a test holds the
fonts to. Liberation's kerning, in GPOS and in the legacy table, is dropped
for Adobe's, which the reference applies, so that the two do not add up: each pair the metrics kern is kerned by as much, and no other, but
for a pair with a space, which the reference never kerns: it sets each word
on its own. And a
line is as tall as Prawn makes one of Adobe's: the ascender and the descender
are the metrics', and the gap between lines is what the font's bounding box
holds beyond them.

A modified font, and the Open Font License reserves the names
Liberation, Arimo, Tinos and Cousine: so each file is renamed, and its
copyright points at the licence that ships beside it, LICENSE-stand-ins, which
keeps the original notice.

Each face is drawn on a grid of 16,000 units per em (see prawn_grid.py),
which holds Adobe's thousandths exactly: every width and every kerning pair
is a whole 16 units of it, as the reference measures them.

Usage, with fontTools 4.60.1 on the path:

    python3 scripts/fonts/cut-stand-ins.py \
        /usr/share/fonts/truetype/liberation AFM-DIR crates/adocpdf-theme

The faces read are those of Debian's fonts-liberation 1:2.1.5. AFM-DIR holds
Adobe's metrics of the twelve fonts, as the Prawn gem in the reference's
container ships them: `scripts/fonts/adobe-metrics.sh` copies them out. Each
input is checked against the SHA-256 pinned below.
"""

import hashlib
import io
import sys
from pathlib import Path

# The helper beside this script; no bytecode is left beside it.
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from fontTools import agl, subset
from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from fontTools.ttLib.tables import otTables

from prawn_grid import regrid

# Debian's fonts-liberation 1:2.1.5, and the AFM files of prawn 2.4.0, by
# SHA-256.
PINNED = {
    "LiberationSans-Regular.ttf": "075e71be4c58beda172ecb574a799308f04c3d054c6a5b7434954d3b0f1b28d8",
    "LiberationSans-Bold.ttf": "b72c65e551d653b54217ffad0d1454ce0657e4e8d4a28bcc79e0acd2598f4bf3",
    "LiberationSans-Italic.ttf": "4ccb79043bd3a6d131b5a53901abb21261b1417f6052b38a9fa9716a4e5a3d81",
    "LiberationSans-BoldItalic.ttf": "64263238517af60213cdb469165fc7e9acd0c09c35f4155f924a379f97125a57",
    "LiberationSerif-Regular.ttf": "350f4ffd773cae53560c63dca3d89a5070595614fde12f772bf43feb63d81064",
    "LiberationSerif-Bold.ttf": "bb033fae52dcbf67a55494a08829aaa788324624d72a195af7f93da3061c928f",
    "LiberationSerif-Italic.ttf": "c1882fbb05e78537b9c39dad3c07c4f231c987a3747b20c8745737aed50cd488",
    "LiberationSerif-BoldItalic.ttf": "10ec0fa22bc6f12a239d600c051752884d155997aafd19ebc24c4f4a8d2b98d0",
    "LiberationMono-Regular.ttf": "d18235f1e874771f4eaec3ddd6ddb4db849d334bdc6930c5c2185d9344834e62",
    "LiberationMono-Bold.ttf": "50464e64aaadea741fb9516748aee296d570439406be11d63df22294e77ba867",
    "LiberationMono-Italic.ttf": "35c3116d4366eb0e58494d8e432d4ee0c60c5735c7f775ffc096008bd2907c74",
    "LiberationMono-BoldItalic.ttf": "291872531f0e8013df602c412fc570241860e41b1fa1b7972537c27a19024d4d",
    "Helvetica.afm": "db772f2830fb6d000907791d8d26a12524d96943a9a739e520ee855c6b25c96f",
    "Helvetica-Bold.afm": "8b697881c8ee617a177f6f2e2bbc88570b9fd2b9f0e89ecfc0f5507878f988fc",
    "Helvetica-Oblique.afm": "8556038366f9da4aad6d5782ce68afdb96d6d7261da64652f8b5e519110dd91b",
    "Helvetica-BoldOblique.afm": "526e4eeaa2b5d435cbb7cba3ff42285a473ce132aa1caddb39b48a52cc10aaf6",
    "Times-Roman.afm": "86136b527a5acee0c3283d56a6b68fc6a3d60982eb3bb0fb6cc54e83ecc8d77a",
    "Times-Bold.afm": "7104e6af62c53f029013fb0641a81e31c98589c8f27b5ea6289b25b092c74321",
    "Times-Italic.afm": "6cae69b92329193fd85082f0c89ad7a318df8fb5c939d7efe5343f88ab09473c",
    "Times-BoldItalic.afm": "a7358e772726e91aa87015a001563926ad33dc5a7b2eea9680b34cc78aba385c",
    "Courier.afm": "31d72adad79910126b22a5579ec9e179eee86674ecebe3fcff6f76916193af0e",
    "Courier-Bold.afm": "b080c323e07cd956770b4988fe61c5213099ecf567dfb00860cbf50ab1d7e2c1",
    "Courier-Oblique.afm": "bd1426e63d6c4d4378862713d4f71567d3fd0d34d41e11337cf5ea514cd56611",
    "Courier-BoldOblique.afm": "ce0eb54286c3dd853d5017c25e6be684135a14a9e8fb18fcb18d1bd91a607cbc",
}


def pinned(path):
    """The bytes of `path`, if they are the ones pinned for its name."""
    data = path.read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    if digest != PINNED[path.name]:
        raise SystemExit(f"{path}: SHA-256 {digest}, not the pinned {PINNED[path.name]}")
    return data

FAMILIES = {
    "Sans": "Adocpdf Sans",
    "Serif": "Adocpdf Serif",
    "Mono": "Adocpdf Mono",
}
ADOBE = {
    ("Sans", "Regular"): "Helvetica",
    ("Sans", "Bold"): "Helvetica-Bold",
    ("Sans", "Italic"): "Helvetica-Oblique",
    ("Sans", "BoldItalic"): "Helvetica-BoldOblique",
    ("Serif", "Regular"): "Times-Roman",
    ("Serif", "Bold"): "Times-Bold",
    ("Serif", "Italic"): "Times-Italic",
    ("Serif", "BoldItalic"): "Times-BoldItalic",
    ("Mono", "Regular"): "Courier",
    ("Mono", "Bold"): "Courier-Bold",
    ("Mono", "Italic"): "Courier-Oblique",
    ("Mono", "BoldItalic"): "Courier-BoldOblique",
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


def adobe_metrics(path):
    """The width an AFM file gives each character, the kerning it gives each
    pair, by character, and how far the font reaches, in thousandths of an
    em."""
    widths = {}
    pairs = {}
    reach = {}
    for line in pinned(path).decode("latin-1").splitlines():
        if line.startswith(("Ascender ", "Descender ", "FontBBox ")):
            key, *values = line.split()
            reach[key] = [int(value) for value in values]
        elif line.startswith("C "):
            fields = dict(
                field.strip().split(" ", 1)
                for field in line.split(";")
                if " " in field.strip()
            )
            letter = agl.toUnicode(fields["N"])
            if len(letter) == 1:
                widths[ord(letter)] = int(fields["WX"])
        elif line.startswith("KPX "):
            _, left, right, amount = line.split()
            left, right = agl.toUnicode(left), agl.toUnicode(right)
            if len(left) == 1 and len(right) == 1 and " " not in (left, right):
                pairs[(ord(left), ord(right))] = int(amount)
    ascender, descender = reach["Ascender"][0], reach["Descender"][0]
    _, bottom, _, top = reach["FontBBox"]
    gap = (top - bottom) - (ascender - descender)
    return widths, pairs, (ascender, descender, gap)


def reach(font, ascender, descender, gap):
    """Makes the font reach as far as `ascender`, `descender` and `gap` say,
    wherever a program may read it from."""
    step = font["head"].unitsPerEm // 1000
    ascender, descender, gap = (value * step for value in (ascender, descender, gap))
    hhea = font["hhea"]
    hhea.ascent, hhea.descent, hhea.lineGap = ascender, descender, gap
    os2 = font["OS/2"]
    os2.sTypoAscender, os2.sTypoDescender, os2.sTypoLineGap = ascender, descender, gap


def kern(font, pairs):
    """Kerns each pair by Adobe's amount, as the font's only `kern` feature.

    feaLib builds a GPOS of the feature alone, so it is built that way and its
    lookups are moved into the font's own GPOS, beside the features that
    compose and place accents, which are kept."""
    cmap = font.getBestCmap()
    step = font["head"].unitsPerEm // 1000
    rules = [
        f"pos {cmap[left]} {cmap[right]} {amount * step};"
        for (left, right), amount in sorted(pairs.items())
        if left in cmap and right in cmap
    ]
    if not rules:
        return
    kept = font["GPOS"] if "GPOS" in font else None
    body = "\n".join(rules)
    addOpenTypeFeaturesFromString(
        font, f"feature kern {{\n{body}\n}} kern;\n", tables={"GPOS"}
    )
    if kept is None:
        return
    built = font["GPOS"].table
    table = kept.table
    lookups = table.LookupList.Lookup
    first = len(lookups)
    lookups.extend(built.LookupList.Lookup)
    table.LookupList.LookupCount = len(lookups)
    feature = built.FeatureList.FeatureRecord[0].Feature
    feature.LookupListIndex = [first + index for index in feature.LookupListIndex]
    feature.LookupCount = len(feature.LookupListIndex)
    record = otTables.FeatureRecord()
    record.FeatureTag = "kern"
    record.Feature = feature
    # Feature records are kept in order of their tags, as the format asks; the
    # one added shifts the index of every record after it.
    records = table.FeatureList.FeatureRecord
    at = sum(1 for existing in records if existing.FeatureTag < "kern")
    records.insert(at, record)
    table.FeatureList.FeatureCount = len(records)
    for script in table.ScriptList.ScriptRecord:
        systems = [script.Script.DefaultLangSys] + [
            language.LangSys for language in script.Script.LangSysRecord
        ]
        for system in systems:
            if system is None:
                continue
            indices = [index + (index >= at) for index in system.FeatureIndex]
            system.FeatureIndex = sorted(indices + [at])
            system.FeatureCount = len(system.FeatureIndex)
    font["GPOS"] = kept


def fit(font, widths):
    """Gives each character exactly the width `widths` has for it. Where
    that is more than half a thousandth from the one it has, the outline is
    narrowed to the new width, or centred in it, and drawn afresh, so that a
    glyph made of others is fitted too; elsewhere only the advance moves."""
    cmap = font.getBestCmap()
    glyphs = font["glyf"]
    metrics = font["hmtx"]
    shapes = font.getGlyphSet()
    em = font["head"].unitsPerEm
    for letter, width in widths.items():
        if letter not in cmap:
            continue
        name = cmap[letter]
        advance, lsb = metrics[name]
        wanted = width * em // 1000
        if abs(advance * 1000 / em - width) <= 0.5:
            metrics[name] = (wanted, lsb)
            continue
        if wanted < advance:
            transform = (wanted / advance, 0, 0, 1, 0, 0)
        else:
            transform = (1, 0, 0, 1, (wanted - advance) // 2, 0)
        pen = TTGlyphPen(shapes)
        shapes[name].draw(TransformPen(pen, transform))
        glyph = pen.glyph()
        glyph.recalcBounds(glyphs)
        glyphs[name] = glyph
        metrics[name] = (wanted, getattr(glyph, "xMin", 0))


def cut(source, target, family, style, metrics):
    widths, pairs, vertical = metrics
    # The source's timestamps are kept, so that a second cut is the same file.
    font = TTFont(io.BytesIO(pinned(source)), recalcTimestamp=False)
    if "FFTM" in font:
        del font["FFTM"]
    # Every glyph and every feature is kept but Liberation's kerning; the
    # subsetter is what drops a feature with the lookups only it uses, and the
    # hinting.
    features = sorted(
        {
            record.FeatureTag
            for table in ("GSUB", "GPOS")
            if table in font
            for record in font[table].table.FeatureList.FeatureRecord
        }
        - {"kern"}
    )
    options = subset.Options()
    options.layout_features = features
    options.layout_scripts = ["*"]
    options.legacy_kern = False
    options.hinting = False
    options.name_IDs = []
    options.notdef_outline = True
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=font.getBestCmap().keys())
    subsetter.subset(font)
    if "kern" in font:
        del font["kern"]
    font, _ = regrid(font, target.name)
    fit(font, {letter: widths[letter] for letter in windows_1252() if letter in widths})
    kern(font, pairs)
    reach(font, *vertical)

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
    source, metrics, crate = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
    table = []
    for kind, family in FAMILIES.items():
        for style, (file_style, written) in STYLES.items():
            adobe = ADOBE[(kind, style)]
            widths, pairs, vertical = adobe_metrics(metrics / f"{adobe}.afm")
            cut(
                source / f"Liberation{kind}-{style}.ttf",
                crate / "assets" / "fonts" / f"adocpdf-{kind.lower()}-{file_style}.ttf",
                family,
                written,
                (widths, pairs, vertical),
            )
            table += [
                f"adocpdf-{kind.lower()}-{file_style}.ttf {letter} {widths[letter]}"
                for letter in windows_1252()
                if letter in widths
            ]
    (crate / "reference" / "stand-in-widths.txt").write_text("\n".join(table) + "\n")


if __name__ == "__main__":
    main()
