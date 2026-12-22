"""Run with uv run --with pillow --with resvg-py scripts/art.py from the repo root."""
from pathlib import Path
from io import BytesIO
import json
from urllib.request import urlopen
from PIL import Image, ImageDraw
import resvg_py

out = Path("apps/desktop/assets")
png = resvg_py.svg_to_bytes(svg_string=(out/"mark.svg").read_text(), width=1024, height=1024)
icon = Image.open(BytesIO(png))
icon.resize((128,128), Image.Resampling.LANCZOS).save(out/"mark.png")
icon.save(out/"mark.ico", sizes=[(i,i) for i in (16,24,32,48,64,128,256)])
mac = Image.new("RGBA",(1024,1024))
mac.alpha_composite(icon.resize((836,836),Image.Resampling.LANCZOS),(94,94))
mac.save(out/"mark.icns")

# Public domain Natural Earth 1:110m land. Each bit is a half-degree sample.
land = Path("target/land.json")
if not land.exists():
    land.parent.mkdir(exist_ok=True)
    land.write_bytes(urlopen("https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_110m_land.geojson",timeout=30).read())
mask = Image.new("1",(720,360))
draw = ImageDraw.Draw(mask)
for feature in json.loads(land.read_text())["features"]:
    geom = feature["geometry"]
    polys = geom["coordinates"] if geom["type"]=="MultiPolygon" else [geom["coordinates"]]
    for poly in polys:
        for i,ring in enumerate(poly):
            draw.polygon([((x+180)*2,(90-y)*2) for x,y in ring],fill=int(i==0))
(out/"earth.bits").write_bytes(mask.tobytes())
