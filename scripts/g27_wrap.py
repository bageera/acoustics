"""Canonical RIFF (fmt tag 1, real sizes) wrapper for raw 16-bit LE PCM.
The container ffmpeg's wav muxer emits WAVE_FORMAT_EXTENSIBLE streaming
headers that the classic-PCM corpus parser correctly rejects (the G24-E
lesson) — so the gate decodes to RAW s16le and wraps canonically."""
import struct, sys

pcm_path, out_path, rate, channels = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
pcm = open(pcm_path, "rb").read()
if len(pcm) % (2 * channels) != 0:
    raise SystemExit(f"pcm length {len(pcm)} not frame-aligned")
dl = len(pcm)
wav = (
    b"RIFF" + struct.pack("<I", 36 + dl) + b"WAVE" +
    b"fmt " + struct.pack("<IHHIIHH", 16, 1, channels, rate, rate * channels * 2, channels * 2, 16) +
    b"data" + struct.pack("<I", dl) + pcm
)
open(out_path, "wb").write(wav)
print(out_path, len(wav))
