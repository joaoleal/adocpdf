"""The grid a shipped font is drawn on, so that Prawn's numbers fit it.

Prawn measures a glyph in whole thousandths of an em, cut down, and kerns
by the font's own amount, unrounded. No units per em holds both exactly for
a font drawn at 2,048: the least common multiple of 1,000 and 2,048 is
128,000, and the format allows 16,384. 16,000 holds every thousandth
exactly, 16 units each, and rounds a kerning pair by at most 1/32,000 em.

A font whose values would overflow at 16,000 falls back to 1,000, where
every thousandth is still exact and a pair rounds by at most 1/2,000 em; an
AFM font's pairs, in whole thousandths, are exact at either.
"""

import io
import struct

from fontTools.ttLib import TTFont
from fontTools.ttLib.scaleUpem import scale_upem

FINE = 16000
COARSE = 1000


def regrid(font, label):
    """`font` drawn again at 16,000 units per em if every table still
    compiles there, else at 1,000, and the units chosen. A value that no
    longer fits its field stops the compiler, so nothing overflows unseen;
    the face that fell back is named, with the value that did not fit."""
    kept = io.BytesIO()
    font.save(kept)
    for units in (FINE, COARSE):
        scaled = TTFont(io.BytesIO(kept.getvalue()), recalcTimestamp=False)
        scale_upem(scaled, units)
        try:
            scaled.save(io.BytesIO())
        except (AssertionError, struct.error, OverflowError) as error:
            print(f"{label}: does not fit {units} units per em: {str(error)[:160]}")
            continue
        if units != FINE:
            print(f"{label}: drawn at {units} units per em instead of {FINE}")
        return TTFont(io.BytesIO(_saved(scaled)), recalcTimestamp=False), units
    raise SystemExit(f"{label}: fits no grid")


def _saved(font):
    out = io.BytesIO()
    font.save(out)
    return out.getvalue()


def prawn_thousandths(value, em):
    """What Prawn makes of `value` in a font of `em` units: Ruby's
    `Integer(value * (1000.0 / em))`, which truncates toward zero."""
    return int(value * (1000.0 / em))
