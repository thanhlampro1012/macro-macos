"""Prepare standalone, offline UI and regression test fixtures."""
from pathlib import Path
root = Path(__file__).resolve().parents[1]
ui = root / "ui"
out = root / "build" / "preview"
out.mkdir(parents=True, exist_ok=True)
html = (ui / "index.html").read_text(encoding="utf8")
for tag, source in (("STYLE","style.css"),("CORE","core.js"),("APP","app.js")):
    html = html.replace("/*"+tag+"*/", (ui / source).read_text(encoding="utf8"))
(out / "index.html").write_text(html, encoding="utf8")
(root / "dist").mkdir(exist_ok=True)
(root / "dist/MacroMacOS-Preview.html").write_text(html, encoding="utf8")
test = (root / "tests/ui.js").read_text(encoding="utf8")
(out / "test.html").write_text(html.replace("</body>", "<script>"+test+"</script></body>"), encoding="utf8")
