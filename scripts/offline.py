"""Pack the built demo as one local HTML document with a module worker."""
import base64
import json
from pathlib import Path
import re

root = Path(__file__).resolve().parents[1]
web = root / "web"


def encode(name):
    return base64.b64encode((web / name).read_bytes()).decode("ascii")


def script(name):
    return re.sub(r'^import .*?;$', '', (web / 'js' / name).read_text(), flags=re.M)


worker = (web / "wasm/shf_wasm.js").read_text()
worker += "\n" + script("worker.js").replace(
    "init();",
    '__wbg_init({module_or_path:Uint8Array.from(atob("'
    + encode("wasm/shf_wasm_bg.wasm")
    + '"),c=>c.charCodeAt(0))});',
)
ui = "\n".join(map(script, ("icons.js", "audio.js", "board.js", "ui.js")))
ui = ("const workerURL = URL.createObjectURL(new Blob([" + json.dumps(worker)
      + "],{type:'text/javascript'}));\n" +
      ui.replace('new URL("./worker.js", import.meta.url)', "workerURL"))
html = (web / 'index.html').read_text().replace(
    'assets/fish.svg', 'data:image/svg+xml;base64,' + encode("assets/fish.svg")
).replace(
    '<link rel="stylesheet" href="css/style.css" />',
    '<style>' + (web / 'css/style.css').read_text().replace(
        '../assets/inter.woff2', 'data:font/woff2;base64,' + encode('assets/inter.woff2')) + '</style>'
).replace(
    '<script src="js/ui.js" type="module"></script>',
    '<script type="module">' + ui + '</script>'
)
# The portable document contains the engine directly. It never needs a
# manifest, a service worker or files from the hosted version.
html = re.sub(r'    <link rel="(?:manifest|apple-touch-icon)"[^>]+>\n', '', html)
html = html.replace('    <script src="js/offline.js" defer></script>', '')
html = re.sub(r'      <details id="offline">.*?</details>',
              '      <p>This file includes the engine for offline play.</p>', html, flags=re.S)
html = html.replace("</head>", "<!-- " + (web / "assets/Inter-LICENSE.txt").read_text() + " -->\n</head>")
assert "workerURL," in html and "module_or_path:Uint8Array" in html
(root / "target/SecondHandFish.html").write_text(html)
