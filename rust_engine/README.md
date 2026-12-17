# StegoLab — Rust Engine (initial implementation)

A modular Rust crate with a Python extension interface. The initial working
backend is **PNG/image RGB LSB embedding and extraction**. Audio, video and
adaptive image modules are explicit extension points, not claimed as completed
features.

## Architecture

```text
rust_engine/
├── Cargo.toml
├── pyproject.toml
├── src/
│   ├── lib.rs                 # PyO3 module and public Python API
│   ├── image.rs               # Image decode/PNG encode helpers
│   ├── audio.rs               # Audio backend boundary (planned)
│   ├── video.rs               # Video backend boundary (planned)
│   ├── error.rs               # Shared error types
│   ├── encoder/
│   │   ├── lsb.rs             # Working RGB LSB encoder
│   │   └── adaptive.rs        # Reserved adaptive encoder boundary
│   ├── decoder/
│   │   └── extractor.rs      # Header, extraction and checksum validation
│   └── algorithms/mod.rs     # Capacity calculations
└── tests/round_trip.rs
```

## What works

- Reads supported image formats (PNG/JPEG) and emits a PNG stego-image.
- Embeds opaque payload bytes in the RGB channel least-significant bits.
- Uses a format marker, 64-bit payload length and SHA-256 integrity checksum.
- Extracts the payload and rejects invalid headers or checksum mismatches.
- Exposes `encode_lsb`, `decode_lsb` and `capacity_bytes` to Python.

## Security and engineering notes

- **Encrypt before embedding.** This engine does not encrypt data or manage keys.
  The intended application-layer flow is Argon2id key derivation + AES-256-GCM,
  then pass the resulting ciphertext bytes to `encode_lsb`.
- SHA-256 here detects accidental/casual payload corruption; it is not a
  substitute for authenticated encryption. AES-GCM should provide authenticity.
- LSB embedding is detectable by statistical steganalysis and is not suitable
  for high-assurance covert communication. Do not describe this implementation
  as undetectable or production-secure.
- JPEG input is decoded and the output is PNG; lossy re-encoding after embedding
  will destroy the hidden payload.
- RGB conversion discards alpha. Capacity is approximately 3 bits per pixel,
  less the 48-byte header.
- Audio/video and adaptive embedding functions currently return an explicit
  unsupported-feature error. Their modules are architectural placeholders.

## Requirements

- Rust toolchain (stable; install via <https://rustup.rs>)
- Python 3.9+
- Maturin (`python -m pip install maturin`)

## Build and install for local development

From this directory, create/activate a Python virtual environment, then run:

```bash
python -m pip install maturin
maturin develop --release
```

If developing from a shell without an active virtual environment, use:

```bash
maturin build --release
```

Install the generated wheel from `target/wheels/` with `python -m pip install <wheel-file>`.

## Run Rust tests

```bash
cargo test
```

## Python API

```python
import stego_core

stego_png: bytes = stego_core.encode_lsb(cover_png_bytes, encrypted_payload_bytes)
recovered: bytes = stego_core.decode_lsb(stego_png)
maximum_payload_bytes: int = stego_core.capacity_bytes(width, height)
```

The extension raises Python `ValueError` for invalid images, insufficient
capacity, invalid stego headers, truncated data or checksum failures.

## Next implementation milestones

1. Add integration tests against Python and malformed-image/payload cases.
2. Add WAV/PCM audio LSB with format validation and round-trip tests.
3. Add frame-based video support with explicit FFmpeg orchestration.
4. Implement adaptive embedding with a deterministic decoder and measurable
   image-quality/steganalysis evaluation before exposing it to users.
5. Benchmark Rust against the Python prototype on identical test fixtures.
