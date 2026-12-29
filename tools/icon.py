"""Draw the app's Command keycap directly into a multiresolution ICNS."""
from math import hypot
from pathlib import Path
from struct import pack
from zlib import compress, crc32


def chunk(tag, content):
    return pack(">I",len(content)) + tag + content + pack(">I",crc32(tag+content))


def paint(a, b, alpha):
    alpha = max(0,min(1,alpha))
    return [round(x+(y-x)*alpha) for x,y in zip(a,b)]


def icon(size):
    pixel = 1/size
    raw = bytearray()
    for j in range(size):
        raw.append(0)
        for i in range(size):
            x,y = (i+.5)*pixel-.5, (j+.5)*pixel-.5
            u,v = abs(x),abs(y+.018)
            edge = hypot(max(u-.226,0),max(abs(y)-.226,0))-.186
            if edge > pixel:
                raw.extend(bytes(4))
                continue
            shade = .5 + .38*x + .94*y
            rgb = paint((153,137,255),(74,52,220),shade)
            if y>0:
                lip = hypot(max(u-.226,0),max(y-.179,0))-.186
                rgb = paint(rgb,(61,45,183),.5+lip/pixel)
            # The four loops of the Command glyph share two crossing stems.
            radius = .077
            loop = abs(hypot(u-.164,v-.164)-radius)
            distance = min(loop, hypot(u-.087,max(v-.164,0)),hypot(v-.087,max(u-.164,0)))
            rgb = paint(rgb,(255,255,255),.5+(.027-distance)/pixel)
            alpha = round(255*max(0,min(1,.5-edge/pixel)))
            raw.extend([*rgb,alpha])
    hdr = pack(">2I5B",size,size,8,6,0,0,0)
    return b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",hdr)+chunk(b"IDAT",compress(raw,9))+chunk(b"IEND",b"")


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[1]
    body = bytearray()
    for name, pixels in [(b"icp4",16),(b"icp5",32),(b"icp6",64),(b"ic07",128),(b"ic08",256),(b"ic09",512),(b"ic10",1024)]:
        png = icon(pixels)
        body.extend(name+pack(">I",8+len(png))+png)
    (root/"ui/AppIcon.icns").write_bytes(b"icns"+pack(">I",len(body)+8)+body)
