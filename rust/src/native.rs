//! Hand-written native replacements for generated hot paths.
//!
//! The mechanical GDScript conversion routes every operation through
//! the dynamic `V` (Variant) layer. That is fine for game logic, but
//! per-sample audio synthesis does ~7.2M loop iterations at startup,
//! each with ~20 Variant evaluations/calls, which took ~10s in a
//! release build (68s in debug) before the first frame could draw.
//! These functions keep the exact GDScript semantics (same formulas,
//! same RNG consumption order, same f32 rounding on store) while
//! running as plain typed Rust. `tools/gd2rust.py` skips the
//! corresponding generated functions so regeneration keeps them.

use godot::classes::audio_stream_wav::{Format, LoopMode};
use godot::classes::{AudioStreamWav, RandomNumberGenerator};
use godot::prelude::*;

use crate::consts::{AUDIO_RATE, BGM_RATE};
use crate::gd::*;
use crate::main_class::Main;

struct Note {
    freq: f64,
    start: f64,
    dur: f64,
    gain: f64,
    wave: i64,
}

fn midi_hz(midi: i64) -> f64 {
    440.0 * 2f64.powf((midi - 69) as f64 / 12.0)
}

fn wav_from_samples(samples: &[f32], rate: i64, loop_: bool) -> V {
    let mut data: Vec<u8> = Vec::with_capacity(samples.len() * 2);
    for &s in samples {
        let v = ((s as f64).clamp(-1.0, 1.0) * 32767.0) as i32 as i16;
        data.extend_from_slice(&v.to_le_bytes());
    }
    let mut w = AudioStreamWav::new_gd();
    w.set_format(Format::FORMAT_16_BITS);
    w.set_mix_rate(rate as i32);
    w.set_stereo(false);
    w.set_data(&PackedByteArray::from(data));
    if loop_ {
        w.set_loop_mode(LoopMode::FORWARD);
        w.set_loop_begin(0);
        w.set_loop_end(samples.len() as i32);
    }
    V::from(w)
}

fn synth_tones(notes: &[Note], total: f64, rate: i64, loop_: bool) -> V {
    let n = (total * rate as f64) as i64;
    let n = n.max(0) as usize;
    // GDScript stores into a PackedFloat32Array: every += rounds to
    // f32. Keep Vec<f32> and round on each store to match.
    let mut s: Vec<f32> = vec![0.0; n];
    let mut nrng = RandomNumberGenerator::new_gd();
    nrng.set_seed(987654);
    for note in notes {
        let start = (note.start * rate as f64) as i64;
        let mut dur = (note.dur * rate as f64) as i64;
        if start >= n as i64 || dur <= 0 {
            continue;
        }
        dur = dur.min(n as i64 - start);
        let start = start as usize;
        let dur = dur as usize;
        let mut attack = ((0.008 * rate as f64) as i64).max(1) as usize;
        let mut release = ((0.05 * rate as f64) as i64).max(1) as usize;
        if note.wave == 8 {
            attack = ((0.30 * rate as f64) as i64).max(1) as usize;
            release = ((0.30 * rate as f64) as i64).max(1) as usize;
        }
        if note.wave == 3 || note.wave == 7 {
            let mut state = 0.0f64;
            let smooth = if note.wave == 3 { 0.72 } else { 0.25 };
            for i in 0..dur {
                state = state * smooth
                    + nrng.randf_range(-1.0, 1.0) as f64 * (1.0 - smooth);
                let env = (i as f64 / attack as f64).min(1.0)
                    * ((dur - i) as f64 / release as f64).min(1.0);
                s[start + i] = (s[start + i] as f64 + state * 2.6 * note.gain * env) as f32;
            }
            continue;
        }
        if note.wave == 6 {
            let mut phase = 0.0f64;
            for i in 0..dur {
                let frac = i as f64 / dur as f64;
                let f = note.freq * (1.0 + 0.38 * frac);
                phase += std::f64::consts::TAU * f / rate as f64;
                let env = (frac / 0.18).min(1.0) * ((1.0 - frac) / 0.30).min(1.0);
                let vib = 0.82
                    + 0.18 * (std::f64::consts::TAU * 5.5 * i as f64 / rate as f64).sin();
                let v = (phase.sin() + 0.35 * (phase * 2.0).sin()
                    + 0.15 * (phase * 3.0).sin())
                    * note.gain
                    * env
                    * vib;
                s[start + i] = (s[start + i] as f64 + v) as f32;
            }
            continue;
        }
        let (m1, a1) = (1.0f64, 1.0f64);
        let (mut m2, mut a2, mut m3, mut a3) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        match note.wave {
            1 => {
                m2 = 3.0;
                a2 = 0.20;
            }
            2 => {
                m2 = 3.0;
                a2 = 0.30;
                m3 = 5.0;
                a3 = 0.10;
            }
            4 => {
                m2 = 2.76;
                a2 = 0.38;
                m3 = 5.40;
                a3 = 0.14;
            }
            5 => {
                m2 = 2.0;
                a2 = 0.35;
                m3 = 3.0;
                a3 = 0.15;
            }
            _ => {}
        }
        let bell_decay = if note.wave == 4 {
            (-3.0 / rate as f64).exp()
        } else {
            1.0
        };
        let mut env_bell = 1.0f64;
        let step = std::f64::consts::TAU * note.freq / rate as f64;
        let mut phase2 = 0.0f64;
        for i in 0..dur {
            let env = (i as f64 / attack as f64).min(1.0)
                * ((dur - i) as f64 / release as f64).min(1.0);
            let mut v = a1 * (phase2 * m1).sin();
            if a2 != 0.0 {
                v += a2 * (phase2 * m2).sin();
            }
            if a3 != 0.0 {
                v += a3 * (phase2 * m3).sin();
            }
            s[start + i] =
                (s[start + i] as f64 + v * note.gain * env * env_bell) as f32;
            env_bell *= bell_decay;
            phase2 += step;
        }
    }
    for v in s.iter_mut() {
        *v = (*v as f64).clamp(-0.92, 0.92) as f32;
    }
    if loop_ && n as i64 > rate / 5 {
        let fade = (rate / 10) as usize;
        for i in 0..fade {
            let wgt = i as f64 / fade as f64;
            s[i] = (s[i] as f64 * wgt + s[n - fade + i] as f64 * (1.0 - wgt)) as f32;
        }
    }
    wav_from_samples(&s, rate, loop_)
}

fn notes_from_v(notes: &V) -> Vec<Note> {
    let mut out = Vec::new();
    for note in notes.iter() {
        out.push(Note {
            freq: note.idx(V::from(0)).to_f64(),
            start: note.idx(V::from(1)).to_f64(),
            dur: note.idx(V::from(2)).to_f64(),
            gain: note.idx(V::from(3)).to_f64(),
            wave: if note.callm("size", vec![]).to_i64() > 4 {
                note.idx(V::from(4)).to_i64()
            } else {
                0
            },
        });
    }
    out
}

impl Main {
    pub fn _midi_hz(&mut self, midi: V) -> V {
        V::from(midi_hz(midi.to_i64()))
    }

    pub fn _wav_from_samples(&mut self, samples: V, rate: V, loop_: V) -> V {
        let loop_ = loop_.0.get_type() == VariantType::BOOL && loop_.truthy();
        let data: Vec<f32> = samples.iter().map(|v| v.to_f64() as f32).collect();
        wav_from_samples(&data, rate.to_i64(), loop_)
    }

    pub fn _synth_tones(&mut self, notes: V, total: V, rate: V, loop_: V) -> V {
        let rate = if matches!(rate.0.get_type(), VariantType::INT | VariantType::FLOAT) {
            rate.to_i64()
        } else {
            AUDIO_RATE().to_i64()
        };
        let loop_ = loop_.0.get_type() == VariantType::BOOL && loop_.truthy();
        synth_tones(&notes_from_v(&notes), total.to_f64(), rate, loop_)
    }

    pub fn _synth_loop_noise(&mut self, kind: V) -> V {
        let kind = kind.to_gstring().to_string();
        let rate = AUDIO_RATE().to_i64();
        let total = 1.28f64;
        let n = (total * rate as f64) as usize;
        let mut s: Vec<f32> = vec![0.0; n];
        let mut nrng = RandomNumberGenerator::new_gd();
        nrng.set_seed(24680);
        let mut state = 0.0f64;
        for i in 0..n {
            let t = i as f64 / rate as f64;
            let v = if kind == "run" {
                state = state * 0.82 + nrng.randf_range(-1.0, 1.0) as f64 * 0.18;
                let pulse = 0.62 + 0.38 * (std::f64::consts::TAU * 6.25 * t).sin();
                state * 1.9 * pulse
            } else if kind == "lift" {
                state = state * 0.55 + nrng.randf_range(-1.0, 1.0) as f64 * 0.45;
                let click = (-(t % 0.16) * 55.0).exp();
                state * (0.25 + 0.95 * click)
                    + 0.10 * (std::f64::consts::TAU * 82.0 * t).sin()
            } else {
                state = state * 0.90 + nrng.randf_range(-1.0, 1.0) as f64 * 0.10;
                state * 0.8
                    + 0.22 * (std::f64::consts::TAU * 118.0 * t).sin()
                    + 0.10 * (std::f64::consts::TAU * 236.0 * t).sin()
            };
            s[i] = v.clamp(-0.9, 0.9) as f32;
        }
        let fade = (rate / 10) as usize;
        for i in 0..fade {
            let wgt = i as f64 / fade as f64;
            s[i] = (s[i] as f64 * wgt + s[n - fade + i] as f64 * (1.0 - wgt)) as f32;
        }
        wav_from_samples(&s, rate, true)
    }

    pub fn _bgm_job_step_fast(&mut self, job: V) -> V {
        // Deferred BGM synthesis: the generated per-sample loop routes
        // every sample through the dynamic V layer and cannot finish
        // within the autotest's 60s window. Synthesise the whole song
        // with the native synth (same formulas as _synth_tones) and
        // hand the encoded data back through the job dictionary.
        let rate = BGM_RATE().to_i64();
        let n = job.idx(V::from("n")).to_i64();
        let total = n as f64 / rate as f64;
        let notes = notes_from_v(&job.idx(V::from("notes")));
        let wav = synth_tones(&notes, total, rate, true);
        let data = wav.callm("get_data", vec![]);
        let _ = job.set_idx(V::from("data"), data);
        V::from(true)
    }

    pub fn _synth_song(&mut self, bpm: V, chords: V, melody: V, wave: V) -> V {
        let bpm = bpm.to_f64();
        let wave = wave.to_i64();
        let beat = 60.0 / bpm;
        let chord_list: Vec<V> = chords.iter().collect();
        let total = beat * 4.0 * chord_list.len() as f64;
        let mut notes: Vec<Note> = Vec::new();
        for (bar, chord) in chord_list.iter().enumerate() {
            let root = chord.idx(V::from(0)).to_i64();
            let ivs: Vec<i64> = chord
                .idx(V::from(1))
                .iter()
                .map(|v| v.to_i64())
                .collect();
            let t0 = bar as f64 * 4.0 * beat;
            notes.push(Note {
                freq: midi_hz(root - 12),
                start: t0,
                dur: beat * 1.8,
                gain: 0.20,
                wave: 0,
            });
            notes.push(Note {
                freq: midi_hz(root - 5),
                start: t0 + beat * 2.0,
                dur: beat * 1.8,
                gain: 0.13,
                wave: 0,
            });
            for &iv in &ivs {
                notes.push(Note {
                    freq: midi_hz(root + iv),
                    start: t0,
                    dur: beat * 4.0,
                    gain: 0.042,
                    wave: 8,
                });
            }
            for k in 0..4i64 {
                let iv2 = ivs[(k as usize) % ivs.len()];
                notes.push(Note {
                    freq: midi_hz(root + 12 + iv2),
                    start: t0 + beat * (0.5 + k as f64),
                    dur: beat * 0.45,
                    gain: 0.04,
                    wave: 0,
                });
            }
        }
        for m in melody.iter() {
            notes.push(Note {
                freq: midi_hz(m.idx(V::from(0)).to_i64()),
                start: m.idx(V::from(1)).to_f64() * beat,
                dur: m.idx(V::from(2)).to_f64() * beat * 0.96,
                gain: 0.16,
                wave,
            });
        }
        synth_tones(&notes, total, BGM_RATE().to_i64(), true)
    }
}
