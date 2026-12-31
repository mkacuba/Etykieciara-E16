"""Create a private offline link and QR for a trusted home network."""
import base64
import ipaddress
import os
from pathlib import Path
import subprocess
import sys

os.umask(0o077)
config = Path(sys.argv[1]) if len(sys.argv) > 1 else Path.home() / ".config/etykieciara/server.env"
output = Path(sys.argv[2]) if len(sys.argv) > 2 else config.parent / "Etykieciara.html"
settings = dict(line.split("=", 1) for line in config.read_text().splitlines() if "=" in line)
host, port = settings["ETY_LISTEN"].split(":")
token = settings["ETY_KEY"]
if not token.isalnum() or not ipaddress.IPv4Address(host).is_private or host == "0.0.0.0":
    raise ValueError("Provide the printer host's private IPv4 address and an alphanumeric key")
url = f"http://{host}:{int(port)}/#key={token}"
qr = subprocess.check_output(["qrencode", "-s", "9", "-o", "-"], input=url.encode())
page = output
page.parent.mkdir(parents=True, exist_ok=True)
page.write_text(f"""<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1"><title>Etykieciara · Access</title>
<style>body{{margin:5vh auto;background:#181715;color:#faf7f5;text-align:center;padding:16px;
font:16px/1.5 system-ui;max-width:470px}}img{{width:min(330px,90%);border-radius:16px}}
a{{display:block;background:#ff7849;color:#231408;padding:14px;border-radius:12px;
font-weight:700;text-decoration:none}}small{{color:#c4bbb5}}</style>
<h1>Etykieciara</h1><a href="{url}" rel="noreferrer">Open the editor on this computer</a>
<p>Connect your phone to your home Wi-Fi and scan the code with its camera.</p>
<img alt="Printer access code" src="data:image/png;base64,{base64.b64encode(qr).decode()}">
<p><small>{host} · port {port}<br>This code grants permission to print. Keep it private.</small></p></html>""")
page.chmod(0o600)
print(page)
