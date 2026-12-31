# Viper's opus-pure fork: patch ledger

This repository is a fork of [opus-pure](https://github.com/stephenberry/opus-pure)
kept by the Viper project. Its `viper/*` branches carry a small set of
patches on top of exact opus-pure release commits; `main` and every other
branch are not Viper's and follow their own history. Viper builds
`opus-pure` from one exact commit of a `viper/*` branch, through a Cargo
`[patch.crates-io]` entry, with the feature `scalar`.

This file is the canonical ledger of those patches. Viper's own record of
the fork (how the pin moves, the gate step that checks it, the cargo-deny
source and the licence obligations) is its ADR 0079, "Media decoding".

Base: 06c585ee101304e4801974f8cb931bf253518028
Branch: viper/opus-pure-0.2.6

## Rules

- **Branches.** One long-lived branch per opus-pure release,
  `viper/opus-pure-<version>`, created at the release's commit (0.2.6 was
  published from `06c585ee1013`, "Stamp the changelog for 0.2.6"). A
  `viper/*` branch is never force-pushed, and never deleted while any Viper
  revision pins a commit on it.
- **Markers.** Every changed hunk carries `VIPER-PATCH(<id>)` in a comment,
  with `<id>` matching `[a-z0-9-]+` and naming a row of the ledger below.
  Every file that differs from the base, apart from this one, carries a
  marker. Viper's gate step `opus-pure-fork` fails when the marker ids in the
  pinned commit differ from the ledger ids, or when a changed file carries no
  marker.
  A patch that repeats one mechanical change through a file marks the file
  once, where it imports what the change uses.
- **Viper's own fixes.** Each is one commit whose message starts with its
  marker, and whose ledger row names the report, or says "report pending
  (owner)" while the report waits for the owner's decision. A patch is
  dropped when a crates.io release has its fix, and the fork goes with the
  last of them.
- **Licences.** opus-pure is BSD-3-Clause (`LICENSE`); patched files keep
  their notices and the licence file is unchanged.

## Ledger

| Id | Upstream | Files | Viper proof |
|---|---|---|---|
| mono-disable-inv | Viper's own; report pending (owner) | `src/celt/mod.rs` | `viper-media` `a_stereo_stream_with_a_mono_header_keeps_its_inverted_bands` |
| scalar-only | Viper's own; report pending (owner) | `Cargo.toml`, `src/celt/bands.rs`, `src/celt/kiss_fft.rs`, `src/celt/lpc.rs`, `src/celt/mdct.rs`, `src/celt/mod.rs`, `src/celt/pitch.rs`, `src/celt/pvq.rs`, `src/lib.rs`, `src/silk/nsq_del_dec.rs`, `src/silk/resampler.rs`, `src/silk/sigproc_fix.rs` | `viper-media` `the_scalar_path_decodes_the_same_samples_on_every_host` |
| one-panic-location | Viper's own; report pending (owner) | `src/celt/bands.rs`, `src/celt/kiss_fft.rs`, `src/celt/lpc.rs`, `src/celt/mdct.rs`, `src/celt/mod.rs`, `src/celt/pvq.rs`, `src/celt/quant_bands.rs`, `src/celt/rate.rs`, `src/decoder.rs`, `src/lib.rs`, `src/one_site.rs`, `src/range_coder.rs`, `src/repacketizer.rs`, `src/silk/cng.rs`, `src/silk/dec_api.rs`, `src/silk/decode_core.rs`, `src/silk/decode_frame.rs`, `src/silk/decode_indices.rs`, `src/silk/decode_parameters.rs`, `src/silk/decode_pulses.rs`, `src/silk/gain_quant.rs`, `src/silk/lpc_analysis.rs`, `src/silk/lpc_fit.rs`, `src/silk/nlsf.rs`, `src/silk/nlsf_decode.rs`, `src/silk/nlsf_unpack.rs`, `src/silk/plc.rs`, `src/silk/resampler.rs`, `src/silk/sigproc_fix.rs`, `src/silk/stereo.rs`, `src/soft_clip.rs` | `viper-media` `the_opus_decoder_s_indexing_shares_one_panic_location` |

## mono-disable-inv

A stereo packet decoded by a mono decoder (an Opus stream whose
identification header names 1 channel, or RFC 8251's mono reference
decodes) is downmixed in CELT's frequency domain. libopus's mono decoder
ignores intensity stereo's phase inversion there (`celt_decoder.c`:
`st->disable_inv = channels == 1`), so that a band the encoder coded
inverted does not cancel in the downmix; opus-pure's decoder always passed
`disable_inv = false` to its band decoder, so such bands partly cancelled.
RFC 8251's mono references of vectors 05 to 08 failed `opus_compare` (and
01 and 09 scored 39% and 6%); with the patch every mono reference passes, at
libopus's own scores (Viper issue 5728). The inversion bit is still read, so
the range decoder stays in step.

## scalar-only

opus-pure chooses its SIMD kernels at run time on x86 (AVX, AVX2, FMA,
SSE2) and at compile time on aarch64 (NEON), and their float sums differ
from the portable code's in the last bits, so the same stream decoded to
different samples on different CPUs (every RFC 8251 vector and every test
file of Viper issue 5728 differed byte for byte between the AVX2 and the
portable paths). Under the new feature `scalar`, every `target_arch`
condition in `src/` reads `all(target_arch = …, not(feature = "scalar"))`,
so the crate builds as for an architecture it has no kernels for: the
portable code on every target, no SIMD kernel compiled and no CPU feature
probed. Without the feature nothing changes. Platform `libm` functions on
the decode path (`powf`, `exp2`, `cos`) can still differ in the last bit
between platforms.

## one-panic-location

Every place where Rust code indexes, or calls `clamp`, and may panic keeps a
`core::panic::Location`: 24 bytes with a pointer to the file's name. In a
position-independent program each process relocates that pointer at load, so
the record is memory every process writes, whether or not it plays Opus.
Viper's release program held 716 such records of this crate, 17,184 bytes.
The indexing and `clamp` calls of the decoder that left one now go through
one inlined function each, in `src/one_site.rs`, and share its record: 61
are left, 1,464 bytes. Those are divisions, assertions, `unwrap`s, slice
operations of other kinds, nine indexings the change left as they were, and
the shared functions' own three. The checks and the panics stay, there is no
`unsafe`, and no decoded sample changes. A panic names `one_site.rs`, not
its caller; Viper loses nothing by that, since it catches a decoder's panic
and refuses the packet. Encoder code that Viper's program links, because the
decoder shares its band code, is changed the same way; other encoder code is
unchanged.
