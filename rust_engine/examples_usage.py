"""Python usage after building/installing the extension with maturin."""
from pathlib import Path
import stego_core

cover = Path("cover.png").read_bytes()
# Encrypt sensitive data in Python before embedding. This engine does not manage keys.
encrypted_payload = b"example encrypted bytes"

stego_png = stego_core.encode_lsb(cover, encrypted_payload)
Path("stego.png").write_bytes(stego_png)

recovered = stego_core.decode_lsb(Path("stego.png").read_bytes())
assert recovered == encrypted_payload
print("Recovered payload successfully")
