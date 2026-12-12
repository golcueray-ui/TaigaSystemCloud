// Copyright (c) 2026 Nick Chapman. MIT, engine/licenses/Tether-MIT.txt.
// Adapted from tether-audio/src/capture/windows.rs by TaigaLabs.
// COM and WAVEFORMATEX validation stay on the native capture thread.
/// The decoded shape of the render endpoint's mix format.
#[derive(Clone, Copy, Debug)]
struct MixFormat {
    sample_format: SampleFormat,
    channels: usize,
    sample_rate: u32,
    /// Bytes per single sample (e.g. 4 for f32).
    bytes_per_sample: usize,
    /// Bytes per interleaved frame (`bytes_per_sample * channels`).
    block_align: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SampleFormat {
    F32,
    I16,
    I32,
}
/// Decode a tightly packed interleaved sample buffer in the endpoint's native
/// format into interleaved `f32`. Integer PCM is normalized to `[-1.0, 1.0)`.
#[allow(
    clippy::cast_precision_loss,
    reason = "int-PCM->f32 normalization is inherently lossy and intended"
)]
fn decode_to_f32(bytes: &[u8], format: SampleFormat, bytes_per_sample: usize) -> Vec<f32> {
    bytes
        .chunks_exact(bytes_per_sample)
        .map(|s| match format {
            SampleFormat::F32 => f32::from_le_bytes([s[0], s[1], s[2], s[3]]),
            SampleFormat::I16 => f32::from(i16::from_le_bytes([s[0], s[1]])) / 32_768.0,
            SampleFormat::I32 => {
                i32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f32 / 2_147_483_648.0
            }
        })
        .collect()
}

/// Converts interleaved f32 from the endpoint's channel count + rate to the Opus
/// encoder's. Channel remix is stateless; resampling carries state across calls.
struct FormatConverter {
    in_channels: usize,
    out_channels: usize,
    resampler: Option<LinearResampler>,
}

impl FormatConverter {
    fn new(mix: &MixFormat, out_channels: u8, out_rate: u32) -> Self {
        let out_channels = out_channels as usize;
        // Skip the resampler entirely when rates already match (the common
        // 48 kHz case), so that path stays a verbatim copy with no startup skew.
        let resampler = (mix.sample_rate != out_rate)
            .then(|| LinearResampler::new(out_channels, mix.sample_rate, out_rate));
        Self {
            in_channels: mix.channels,
            out_channels,
            resampler,
        }
    }

    fn process(&mut self, interleaved: Vec<f32>) -> Vec<f32> {
        // Take the decoded buffer by value so the common 48 kHz/stereo path
        // (no remix, no resample) moves it straight through instead of copying.
        let remixed = if self.in_channels == self.out_channels {
            interleaved
        } else {
            remix(&interleaved, self.in_channels, self.out_channels)
        };
        let mut out = match &mut self.resampler {
            Some(r) => r.process(&remixed),
            None => remixed,
        };
        // The encoder (and OS mixers downstream of the client) expect normalized
        // PCM, but WASAPI's float mix can exceed ±1.0 (apps may output >0 dBFS),
        // and a surround downmix sums channels. Clamp so Opus never sees
        // out-of-range input — mirrors the decoder's clamp on the far side.
        for s in &mut out {
            *s = s.clamp(-1.0, 1.0);
        }
        out
    }
}

/// -3 dB (≈ 1/√2), the ITU-R BS.775 attenuation for folding the center and
/// surround channels into a stereo downmix.
const DOWNMIX_GAIN: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// Remix interleaved f32 from `in_channels` to `out_channels`. v1 only ever
/// targets mono or stereo. Stereo: a stereo source passes through, mono
/// duplicates, and a standard 5.1/7.1 source is downmixed per BS.775 (front L/R
/// at unity, center and surrounds at −3 dB) so dialogue in the center channel
/// isn't lost. Mono: a stereo source averages.
fn remix(interleaved: &[f32], in_ch: usize, out_ch: usize) -> Vec<f32> {
    if in_ch == out_ch {
        return interleaved.to_vec();
    }
    let frames = interleaved.len() / in_ch.max(1);
    let mut out = Vec::with_capacity(frames * out_ch);
    for f in 0..frames {
        let src = &interleaved[f * in_ch..f * in_ch + in_ch];
        match out_ch {
            1 => out.push(if in_ch == 1 {
                src[0]
            } else {
                {
                    let (left, right) = downmix_stereo(src);
                    0.5 * (left + right)
                }
            }),
            2 => {
                let (l, r) = downmix_stereo(src);
                out.push(l);
                out.push(r);
            }
            _ => {
                // Not reachable in v1 (encoder caps channels at 2); copy what we
                // can and zero-fill so the frame stays well-formed.
                for c in 0..out_ch {
                    out.push(src.get(c).copied().unwrap_or(0.0));
                }
            }
        }
    }
    out
}

/// Downmix one source frame to a stereo (L, R) pair.
///
/// We assume WASAPI's canonical interleave order (FL, FR, FC, LFE, BL, BR, SL,
/// SR) rather than parsing `dwChannelMask`, which holds for every standard
/// `KSAUDIO_SPEAKER_*` layout. Only the two ubiquitous surround layouts (5.1 =
/// 6ch, 7.1 = 8ch) get the full BS.775 fold-in; any other channel count we don't
/// recognize falls back to the front L/R pair (FL/FR are always indices 0/1) so
/// an exotic layout degrades to plausible stereo rather than a wrong mapping.
fn downmix_stereo(src: &[f32]) -> (f32, f32) {
    match src.len() {
        1 => (src[0], src[0]),
        // 5.1: FL FR FC LFE BL BR (LFE dropped).
        6 => (
            src[0] + DOWNMIX_GAIN * (src[2] + src[4]),
            src[1] + DOWNMIX_GAIN * (src[2] + src[5]),
        ),
        // 7.1: FL FR FC LFE BL BR SL SR (LFE dropped).
        8 => (
            src[0] + DOWNMIX_GAIN * (src[2] + src[4] + src[6]),
            src[1] + DOWNMIX_GAIN * (src[2] + src[5] + src[7]),
        ),
        // Stereo, or an unrecognized layout: front L/R.
        _ => (src[0], src[1]),
    }
}

/// Streaming linear resampler over interleaved f32. Carries the previous call's
/// last frame so interpolation is seamless across WASAPI buffer boundaries.
///
/// Linear interpolation is modest quality, but the rate-conversion path is only
/// hit on non-48 kHz endpoints (uncommon); the 48 kHz fast path bypasses it
/// entirely. A polyphase resampler would be the upgrade if quality complaints
/// surface on 44.1 kHz hardware.
struct LinearResampler {
    channels: usize,
    /// Input frames advanced per output frame (`in_rate / out_rate`).
    step: f64,
    /// Fractional read position; `0` = the carried `prev` frame, `1` = the first
    /// frame of the current input buffer.
    pos: f64,
    /// Last input frame from the previous call (the sample just before `pos = 1`).
    prev: Vec<f32>,
}

impl LinearResampler {
    fn new(channels: usize, in_rate: u32, out_rate: u32) -> Self {
        Self {
            channels,
            step: f64::from(in_rate) / f64::from(out_rate),
            // Start at the first real frame; the synthetic `prev` (zeros) is never
            // read on the first call because `pos` begins at 1.
            pos: 1.0,
            prev: vec![0.0; channels],
        }
    }

    // `pos` is bounded to `[0, n)` by the loop guard, so `floor()` is a
    // non-negative index below `n` and `frac` is in `[0, 1)` — both casts are
    // exact for the ranges they ever see.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "resampler position is bounded to [0, n) and frac to [0, 1)"
    )]
    fn process(&mut self, input: &[f32]) -> Vec<f32> {
        let ch = self.channels;
        let n = input.len() / ch;
        if n == 0 {
            return Vec::new();
        }
        let mut out = Vec::new();
        // Virtual stream E indexed 0..=n: E[0] = prev, E[k] = input frame k-1.
        // Emit while a right neighbour exists inside the current buffer.
        while self.pos < n as f64 {
            let i = self.pos.floor() as usize; // 0..=n-1
            let frac = (self.pos - i as f64) as f32;
            for c in 0..ch {
                let left = if i == 0 {
                    self.prev[c]
                } else {
                    input[(i - 1) * ch + c]
                };
                let right = input[i * ch + c];
                out.push(left + (right - left) * frac);
            }
            self.pos += self.step;
        }
        // Rebase position onto the next buffer and carry this buffer's last frame.
        self.pos -= n as f64;
        let last = (n - 1) * ch;
        self.prev.clear();
        self.prev.extend_from_slice(&input[last..last + ch]);
        out
    }
}

pub(crate) struct Converter {
    mix: MixFormat,
    convert: FormatConverter,
    partial: Vec<u8>,
}
impl Converter {
    pub(crate) fn new(kind: u32, channels: usize, sample_rate: u32) -> Option<Self> {
        if !(1..=8).contains(&channels) || !(8000..=192000).contains(&sample_rate) {
            return None;
        }
        let (sample_format, bytes_per_sample) = match kind {
            1 => (SampleFormat::F32, 4),
            2 => (SampleFormat::I16, 2),
            3 => (SampleFormat::I32, 4),
            _ => return None,
        };
        let mix = MixFormat {
            channels,
            sample_format,
            sample_rate,
            bytes_per_sample,
            block_align: channels * bytes_per_sample,
        };
        Some(Self {
            mix,
            convert: FormatConverter::new(&mix, 1, 48000),
            partial: Vec::with_capacity(960),
        })
    }
    pub(crate) fn feed(&mut self, bytes: &[u8], mut send: impl FnMut(&[u8]) -> bool) -> bool {
        let m = self.mix;
        if !bytes.len().is_multiple_of(m.block_align)
            || bytes.len() > m.block_align * m.sample_rate as usize / 4
        {
            return false;
        }
        let samples = decode_to_f32(bytes, m.sample_format, m.bytes_per_sample);
        for f in self.convert.process(samples) {
            self.partial
                .extend_from_slice(&((f * 32767.0).round() as i16).to_le_bytes());
            if self.partial.len() == 960 {
                let active = send(&self.partial);
                self.partial.clear();
                if !active {
                    return false;
                }
            }
        }
        true
    }
}
#[test]
fn pcm_boundaries() {
    assert!(Converter::new(2, 9, 48000).is_none());
    let mut c = Converter::new(2, 2, 48000).unwrap();
    assert!(!c.feed(&[1, 2, 3], |_| panic!()));
    let input = [0u8, 64, 0, 64].repeat(960);
    let mut packets = 0;
    for piece in input.chunks(256) {
        assert!(c.feed(piece, |p| {
            packets += 1;
            assert_eq!(p.len(), 960);
            assert_eq!(p[0..2], [0, 64]);
            true
        }));
    }
    assert_eq!(packets, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decode_f32_round_trips_samples() {
        let mut bytes = Vec::new();
        for v in [0.25f32, -0.5, 1.0] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        let out = decode_to_f32(&bytes, SampleFormat::F32, 4);
        assert_eq!(out, vec![0.25, -0.5, 1.0]);
    }

    #[test]
    fn decode_i16_normalizes_to_unit_range() {
        let mut bytes = Vec::new();
        for v in [i16::MAX, i16::MIN, 0] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        let out = decode_to_f32(&bytes, SampleFormat::I16, 2);
        assert!((out[0] - 0.999_97).abs() < 1e-3);
        assert_eq!(out[1], -1.0);
        assert_eq!(out[2], 0.0);
    }

    #[test]
    fn remix_passthrough_when_equal() {
        let input = vec![1.0, 2.0, 3.0, 4.0];
        assert_eq!(remix(&input, 2, 2), input);
    }

    #[test]
    fn remix_mono_to_stereo_duplicates() {
        let input = vec![0.3, -0.7];
        assert_eq!(remix(&input, 1, 2), vec![0.3, 0.3, -0.7, -0.7]);
    }

    #[test]
    fn remix_5_1_to_stereo_folds_center_and_rears() {
        // One 5.1 frame (FL, FR, FC, LFE, BL, BR). LFE is dropped; FC and the
        // back pair fold into L/R at -3 dB (BS.775).
        let input = vec![0.1, 0.2, 0.3, 0.4, 0.5, 0.6];
        let out = remix(&input, 6, 2);
        let l = 0.1 + DOWNMIX_GAIN * (0.3 + 0.5);
        let r = 0.2 + DOWNMIX_GAIN * (0.3 + 0.6);
        assert!((out[0] - l).abs() < 1e-6, "L={}, want {l}", out[0]);
        assert!((out[1] - r).abs() < 1e-6, "R={}, want {r}", out[1]);
    }

    #[test]
    fn remix_7_1_to_stereo_folds_center_rears_and_sides() {
        // 7.1 frame (FL, FR, FC, LFE, BL, BR, SL, SR).
        let input = vec![0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8];
        let out = remix(&input, 8, 2);
        let l = 0.1 + DOWNMIX_GAIN * (0.3 + 0.5 + 0.7);
        let r = 0.2 + DOWNMIX_GAIN * (0.3 + 0.6 + 0.8);
        assert!((out[0] - l).abs() < 1e-6);
        assert!((out[1] - r).abs() < 1e-6);
    }

    #[test]
    fn remix_unrecognized_layout_falls_back_to_front_pair() {
        // A 3-channel source we don't have a BS.775 mapping for: take FL/FR.
        let input = vec![0.1, 0.2, 0.3];
        assert_eq!(remix(&input, 3, 2), vec![0.1, 0.2]);
    }

    #[test]
    fn remix_stereo_to_mono_averages() {
        let input = vec![0.4, 0.6];
        assert_eq!(remix(&input, 2, 1), vec![0.5]);
    }

    #[test]
    fn resampler_doubles_frame_count_at_2x_in_steady_state() {
        // 24 kHz -> 48 kHz: step 0.5, so ~2 output frames per input frame.
        let mut r = LinearResampler::new(1, 24_000, 48_000);
        // Prime, then measure a steady-state buffer (first call drops a leading
        // partial frame by design).
        let _ = r.process(&[0.0, 1.0, 2.0, 3.0]);
        let out = r.process(&[4.0, 5.0, 6.0, 7.0]);
        assert_eq!(out.len(), 8, "4 input frames at 2x -> 8 output frames");
        // A monotonically rising ramp stays monotonic through interpolation.
        for w in out.windows(2) {
            assert!(w[1] >= w[0], "ramp must stay monotonic: {out:?}");
        }
    }

    #[test]
    fn resampler_halves_frame_count_at_half_rate() {
        // 48 kHz -> 24 kHz: step 2.0, so ~half as many output frames.
        let mut r = LinearResampler::new(1, 48_000, 24_000);
        let _ = r.process(&[0.0, 1.0, 2.0, 3.0]);
        let out = r.process(&[4.0, 5.0, 6.0, 7.0]);
        assert_eq!(out.len(), 2, "4 input frames at 0.5x -> 2 output frames");
    }

    #[test]
    fn resampler_preserves_stereo_interleaving() {
        let mut r = LinearResampler::new(2, 24_000, 48_000);
        // Two stereo frames: L rising, R falling.
        let out = r.process(&[0.0, 1.0, 1.0, 0.0]);
        assert!(out.len().is_multiple_of(2), "output stays frame-aligned");
    }

    /// Downsampling (`step > 1`) across many *small* buffers must keep `pos`
    /// bounded (it's a phase accumulator, not a running offset) and converge to
    /// the correct long-run output rate — the case a single-buffer test misses.
    #[test]
    fn resampler_downsampling_stays_bounded_over_many_small_buffers() {
        // 96 kHz -> 48 kHz, step = 2.0, fed one frame at a time.
        let mut r = LinearResampler::new(1, 96_000, 48_000);
        let mut total_out = 0usize;
        let buffers = 10_000;
        for i in 0..buffers {
            let out = r.process(&[i as f32]);
            total_out += out.len();
            // The invariant the index math relies on: `pos < 1` would be ideal,
            // but the contract that prevents drift/OOB is simply that `pos` never
            // runs away. With step=2 and 1-frame buffers it stays well under 3.
            assert!(
                r.pos.is_finite() && (0.0..3.0).contains(&r.pos),
                "pos drifted out of bounds: {}",
                r.pos
            );
        }
        // ~half as many output frames as input (one buffer of startup slack).
        let expected = buffers / 2;
        assert!(
            total_out.abs_diff(expected) <= 1,
            "downsampled output rate drifted: got {total_out}, want ~{expected}"
        );
    }

    /// Interpolation must be seamless across buffer boundaries: resampling a ramp
    /// split into two calls equals resampling the joined ramp in one call (modulo
    /// the documented one-frame startup), proving the carried `prev` frame stitches
    /// the seam correctly rather than restarting at each buffer.
    #[test]
    fn resampler_is_continuous_across_buffer_boundaries() {
        let ramp: Vec<f32> = (0..16).map(|i| i as f32).collect();

        let mut whole = LinearResampler::new(1, 24_000, 48_000);
        let out_whole = whole.process(&ramp);

        let mut split = LinearResampler::new(1, 24_000, 48_000);
        let mut out_split = split.process(&ramp[..8]);
        out_split.extend(split.process(&ramp[8..]));

        assert_eq!(
            out_whole.len(),
            out_split.len(),
            "same input must yield the same number of output frames"
        );
        for (a, b) in out_whole.iter().zip(&out_split) {
            assert!((a - b).abs() < 1e-6, "seam diverged: {a} vs {b}");
        }
    }

    /// Out-of-range float (WASAPI's mix can exceed ±1.0) is clamped before it
    /// reaches the encoder.
    #[test]
    fn converter_clamps_out_of_range_samples() {
        let mix = MixFormat {
            sample_format: SampleFormat::F32,
            channels: 2,
            sample_rate: 48_000,
            bytes_per_sample: 4,
            block_align: 8,
        };
        let mut conv = FormatConverter::new(&mix, 2, 48_000);
        let out = conv.process(vec![2.5, -3.0, 0.5, -0.5]);
        assert_eq!(out, vec![1.0, -1.0, 0.5, -0.5]);
    }
}
