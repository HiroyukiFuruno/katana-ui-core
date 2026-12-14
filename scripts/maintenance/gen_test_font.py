"""Regenerate the original KUC leading/TTC test fixture.

Requires FontTools 4.69.1 (generator-only, never a runtime dependency):
  PYTHONPATH=/private/tmp/kuc-fonttools python3 scripts/maintenance/gen_test_font.py /tmp/a.ttf /tmp/b.ttf crates/katana-ui-core/tests/fixtures/kuc-leading.ttc

The two temporary TTFs are intermediate files; only the committed TTC is used.
All outlines and names are original synthetic data authored for this repository.
"""
import sys
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTCollection, TTFont

def make(path, family, gap):
    fb=FontBuilder(1000,isTTF=True); names=['.notdef','space','a','b','中']; glyphs={}
    glyphs['.notdef']=TTGlyphPen(None).glyph()
    for n in names[1:]:
        p=TTGlyphPen(None); p.moveTo((50,0)); p.lineTo((50,700)); p.lineTo((550,700)); p.lineTo((550,0)); p.closePath(); glyphs[n]=p.glyph()
    fb.setupGlyphOrder(names); fb.setupCharacterMap({32:'space',97:'a',98:'b',0x4e2d:'中'}); fb.setupGlyf(glyphs)
    fb.setupHorizontalMetrics({n:(300 if n=='space' else 600,0) for n in names}); fb.setupHorizontalHeader(ascent=800,descent=-200,lineGap=gap)
    fb.setupOS2(sTypoAscender=800,sTypoDescender=-200,sTypoLineGap=gap,usWinAscent=800,usWinDescent=200)
    fb.setupNameTable({'familyName':family,'styleName':'Regular','fullName':family+' Regular','psName':family+'-Regular'}); fb.setupPost(keepGlyphNames=False, formatType=3.0); fb.setupMaxp(); fb.save(path)

make(sys.argv[1],'KucLeadingOne',240); make(sys.argv[2],'KucLeadingTwo',360)
tc=TTCollection(); tc.fonts=[TTFont(sys.argv[1]),TTFont(sys.argv[2])]; tc.save(sys.argv[3])
