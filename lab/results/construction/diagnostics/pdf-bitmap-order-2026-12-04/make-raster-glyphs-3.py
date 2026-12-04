"""Derive raster-glyphs-3.ttf from raster-glyph.ttf: the snowman bitmap is
copied to two more glyphs mapped to U+2604 and U+2605."""
import copy
import sys

from fontTools.ttLib import TTFont

src, dst = sys.argv[1], sys.argv[2]
f = TTFont(src, lazy=False)
cbdt, cblc = f["CBDT"], f["CBLC"]
bitmap = cbdt.strikeData[0]["snowman"]
bitmap.ensureDecompiled()
order = [".notdef", "snowman", "comet", "star"]
f.setGlyphOrder(order)
glyf, hmtx = f["glyf"], f["hmtx"]
for name in order[2:]:
    glyf.glyphs[name] = copy.deepcopy(glyf["snowman"])
    hmtx.metrics[name] = hmtx.metrics["snowman"]
    cbdt.strikeData[0][name] = copy.deepcopy(bitmap)
glyf.glyphOrder = order
for table in f["cmap"].tables:
    table.cmap[0x2604] = "comet"
    table.cmap[0x2605] = "star"
strike = cblc.strikes[0]
strike.indexSubTables[0].lastGlyphIndex = 3
strike.indexSubTables[0].names = order[1:]
strike.bitmapSizeTable.endGlyphIndex = 3
f["maxp"].numGlyphs = 4
f.save(dst)
