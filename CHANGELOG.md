# Changelog

<!-- next-header -->
## [Unreleased]

## 1.1.0

Parity with `libzstd` 1.6.0 and faster multi-threaded and small-frame decoding.

- Match `libzstd` 1.6.0 behavior: reject matches into formatted dictionary headers (PR #4991), bound external history to the window after a full window in streaming (CVE-2026-124851), and enforce block size limits on one-shot raw/RLE blocks and streaming empty blocks.
- Reuse persistent worker threads for one-shot decompression, cache Huffman and FSE tables per worker, and cap `Decoder::set_threads(0)` at 4 threads.
- Faster Huffman decoding (packed X2 entries, narrow loads on x86-64, fused weight counting) and faster stage-3 execution (zero-offset check folded into bounds checks).
- Compute offset table shares directly from normalized counts instead of scanning built tables.

## 1.0.0

First release: a zstd decoder in pure Rust, byte-identical to `libzstd` 1.5.7 on valid frames and differentially fuzzed against it.

- One-shot (`Decoder::decompress_into`, `decompress_into_vec`, `decompress_into_uninit`) and streaming (`Decoder::decompress_stream`, `Reader`) decompression.
- Dictionaries (`Dictionary`), window limits, checksum verification on or off.
- Multi-threaded decompression within a frame with `Decoder::set_threads`, for one-shot, `decompress_stream` and `Reader`, with the same output as serial.
- `Decoder::decompressed_bound` to check the output size of untrusted input before decoding.
- `no_std` support (with `alloc`); threads and `Reader` need the `std` feature.
