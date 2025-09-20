# rsmpeg

A tiny, extensible ffmpeg-like toy in Rust. Start small, grow iteratively.

## Structure

- `crates/core` — core library: primitives, traits, and utilities
- `crates/cli` — CLI frontend (like `ffmpeg` but tiny)

## Roadmap (toy)

- [ ] `probe` command: show guessed MIME and file size
- [ ] MP4 demux/mux (summary + create empty file)

## Quickstart

- Build all crates: `cargo build`
- Run CLI help: `cargo run -p rsmpeg-cli -- --help`
- Probe a file: `cargo run -p rsmpeg-cli -- probe Cargo.toml`
- MP4: summarize: `cargo run -p rsmpeg-cli -- mp4-info input.mp4`
- MP4: write empty: `cargo run -p rsmpeg-cli -- mp4-empty out.mp4`

## Notes

This is intentionally minimal. The `core` crate exposes stable surfaces to grow:

- Traits: `Demuxer`, `Decoder`, `Encoder`, `Muxer` (to be added)
- Utilities: `probe_path()` returns basic metadata
- MP4 helpers: `mp4_read_summary()`, `mp4_write_empty()`

PRs and experiments welcome.
