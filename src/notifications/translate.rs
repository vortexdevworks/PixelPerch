//! Puts other apps' English notifications into the language PixelPerch is
//! shown in. Common lines come from the language files (`phrases.rs`); the
//! rest go to a model that runs on this PC, so no text leaves it. Each
//! language has its own folder, `data\\model-en-<code>`, which
//! `scripts\\model.ps1` fills. In English nothing changes; without the
//! folder, or on a PC short of memory, only the common lines are translated.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use candle_core::{DType, Device, IndexOp, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::marian::{Config, MTModel};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

use super::store::NotifItem;
use crate::i18n::{self, Lang};

static ON: AtomicBool = AtomicBool::new(false);

const GB: u64 = 1 << 30;
/// A PC sold with 8 GB reports a little less.
const LEAST_TOTAL: u64 = 7 * GB;
/// What must be free before the model is loaded.
const LEAST_FREE: u64 = 2 * GB;
/// The model leaves memory after this long without work.
const IDLE: Duration = Duration::from_secs(180);
/// How long a notification waits for its translation.
const PATIENCE: Duration = Duration::from_secs(20);
const PAUSE: Duration = Duration::from_secs(300);
const MOST_CHARS: usize = 500;
const MOST_TOKENS: usize = 200;
const MOST_KEPT: usize = 500;

pub fn set(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

type Job = (Lang, String, Sender<Option<String>>);

#[derive(Default)]
pub struct Translator {
    worker: Option<Sender<Job>>,
    kept: HashMap<(Lang, String), String>,
}

impl Translator {
    pub fn apply(&mut self, items: &mut [NotifItem]) {
        let lang = i18n::current();
        if !ON.load(Ordering::Relaxed) || lang == Lang::En {
            return;
        }
        for i in items {
            i.title = self.lines(lang, &i.title);
            i.body = self.lines(lang, &i.body);
        }
    }

    fn lines(&mut self, lang: Lang, text: &str) -> String {
        if text.chars().count() > MOST_CHARS {
            return text.to_string();
        }
        text.split('\n').map(|l| self.line(lang, l)).collect::<Vec<_>>().join("\n")
    }

    fn line(&mut self, lang: Lang, text: &str) -> String {
        if let Some(t) = super::phrases::translate(text) {
            return t;
        }
        if !looks_english(text) {
            return text.to_string();
        }
        if let Some(t) = self.kept.get(&(lang, text.to_string())) {
            return t.clone();
        }
        match self.ask(lang, text) {
            Some(t) => {
                if self.kept.len() >= MOST_KEPT {
                    self.kept.clear();
                }
                self.kept.insert((lang, text.to_string()), t.clone());
                t
            }
            None => text.to_string(),
        }
    }

    fn ask(&mut self, lang: Lang, text: &str) -> Option<String> {
        let worker = self.worker.get_or_insert_with(|| {
            let (tx, rx) = channel();
            crate::net::spawn("translate", move || work(&rx));
            tx
        });
        let (tx, rx) = channel();
        worker.send((lang, text.to_string(), tx)).ok()?;
        rx.recv_timeout(PATIENCE).ok()?
    }
}

/// The thread that owns the model.
fn work(jobs: &Receiver<Job>) {
    let mut model: Option<(Lang, Model)> = None;
    let mut failed_at: Option<(Lang, Instant)> = None;
    loop {
        let job = if model.is_some() { jobs.recv_timeout(IDLE) } else { jobs.recv().map_err(Into::into) };
        let (lang, text, answer) = match job {
            Ok(job) => job,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                model = None;
                continue;
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        };
        // Another language was chosen: its own model.
        if model.as_ref().is_some_and(|(l, _)| *l != lang) {
            model = None;
        }
        let failed_lately = failed_at.is_some_and(|(l, at)| l == lang && at.elapsed() < PAUSE);
        if model.is_none() && !failed_lately && enough_memory() {
            let dir = crate::config::data_dir().join(format!("model-en-{}", lang.code()));
            match Model::load(&dir) {
                Ok(m) => model = Some((lang, m)),
                Err(e) => {
                    crate::log::debug(&format!("translate: {e}"));
                    failed_at = Some((lang, Instant::now()));
                }
            }
        }
        let out = model.as_mut().and_then(|(_, m)| match m.translate(&text) {
            Ok(t) => (!t.is_empty()).then_some(t),
            Err(e) => {
                crate::log::debug(&format!("translate: {e}"));
                None
            }
        });
        let _ = answer.send(out);
    }
}

fn enough_memory() -> bool {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe { GlobalMemoryStatusEx(&mut m) }.is_ok() && m.ullTotalPhys >= LEAST_TOTAL && m.ullAvailPhys >= LEAST_FREE
}

struct Model {
    net: MTModel,
    config: Config,
    spm: Pieces,
    ids: HashMap<String, u32>,
    words: HashMap<u32, String>,
    /// The target language's token, which models with several ask for first
    /// (`prefix.txt`, such as `>>cmn_Hans<<`).
    prefix: Option<u32>,
}

impl Model {
    fn load(dir: &Path) -> Result<Model, Box<dyn std::error::Error>> {
        let config = read_config(&std::fs::read(dir.join("config.json"))?)?;
        let ids: HashMap<String, u32> = serde_json::from_slice(&std::fs::read(dir.join("vocab.json"))?)?;
        let words = ids.iter().map(|(w, i)| (*i, w.clone())).collect();
        let spm = Pieces::parse(&std::fs::read(dir.join("source.spm"))?).ok_or("source.spm can't be read")?;
        let weights = dir.join("pytorch_model.bin");
        let vb = if weights.exists() {
            VarBuilder::from_pth(weights, DType::F32, &Device::Cpu)?
        } else {
            VarBuilder::from_buffered_safetensors(std::fs::read(dir.join("model.safetensors"))?, DType::F32, &Device::Cpu)?
        };
        let net = MTModel::new(&config, vb)?;
        let prefix = match std::fs::read_to_string(dir.join("prefix.txt")) {
            Ok(token) => Some(*ids.get(token.trim()).ok_or("the token in prefix.txt is not in vocab.json")?),
            Err(_) => None,
        };
        Ok(Model { net, config, spm, ids, words, prefix })
    }

    /// Greedy decoding: the likeliest token each time.
    fn translate(&mut self, text: &str) -> candle_core::Result<String> {
        let unknown = self.ids.get("<unk>").copied().unwrap_or(0);
        let mut input: Vec<u32> = self.spm.split(text).iter().map(|p| self.ids.get(p).copied().unwrap_or(unknown)).collect();
        if let Some(token) = self.prefix {
            input.insert(0, token);
        }
        input.push(self.config.eos_token_id);
        self.net.reset_kv_cache();
        let input = Tensor::new(input.as_slice(), &Device::Cpu)?.unsqueeze(0)?;
        let encoded = self.net.encoder().forward(&input, 0)?;
        let mut out = vec![self.config.decoder_start_token_id];
        for step in 0..MOST_TOKENS {
            // The first pass takes the start token, later ones only the newest.
            let new = Tensor::new(&out[step..], &Device::Cpu)?.unsqueeze(0)?;
            let logits = self.net.decode(&new, &encoded, step)?;
            let last = logits.i((0, logits.dim(1)? - 1))?.to_vec1::<f32>()?;
            let next = best(&last, self.config.pad_token_id);
            if next == self.config.eos_token_id {
                break;
            }
            out.push(next);
        }
        let joined: String = out[1..].iter().filter_map(|i| self.words.get(i)).map(String::as_str).collect();
        Ok(joined.replace('\u{2581}', " ").trim().to_string())
    }
}

/// Newer configs may leave out the forced end token the reader wants.
fn read_config(json: &[u8]) -> serde_json::Result<Config> {
    let mut v: serde_json::Value = serde_json::from_slice(json)?;
    if let Some(o) = v.as_object_mut()
        && o.get("forced_eos_token_id").is_none_or(serde_json::Value::is_null)
        && let Some(eos) = o.get("eos_token_id").cloned()
    {
        o.insert("forced_eos_token_id".into(), eos);
    }
    serde_json::from_value(v)
}

/// The highest score's place, never `banned` (Marian's padding).
fn best(scores: &[f32], banned: u32) -> u32 {
    let allowed = scores.iter().enumerate().filter(|(i, _)| *i != banned as usize);
    allowed.max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |(i, _)| i as u32)
}

/// The pieces of a SentencePiece unigram model, with their scores.
struct Pieces {
    scores: HashMap<String, f32>,
    longest: usize,
}

impl Pieces {
    /// Reads `ModelProto`: field 1 repeats {1: piece, 2: score, 3: type}.
    fn parse(mut data: &[u8]) -> Option<Pieces> {
        let mut scores = HashMap::new();
        while !data.is_empty() {
            let (field, value) = field(&mut data)?;
            let (1, Value::Bytes(mut entry)) = (field, value) else { continue };
            let (mut piece, mut score, mut kind) = (None, 0.0, 1);
            while !entry.is_empty() {
                match self::field(&mut entry)? {
                    (1, Value::Bytes(b)) => piece = std::str::from_utf8(b).ok(),
                    (2, Value::Fixed(f)) => score = f32::from_bits(f),
                    (3, Value::Number(n)) => kind = n,
                    _ => {}
                }
            }
            // Ordinary and user-defined pieces; the rest are markers.
            if let Some(p) = piece.filter(|_| kind == 1 || kind == 4) {
                scores.insert(p.to_string(), score);
            }
        }
        let longest = scores.keys().map(|p| p.chars().count()).max()?;
        Some(Pieces { scores, longest })
    }

    /// The likeliest way to cut `text` into pieces (Viterbi).
    fn split(&self, text: &str) -> Vec<String> {
        let spaced: String = text.split_whitespace().flat_map(|w| std::iter::once('\u{2581}').chain(w.chars())).collect();
        let chars: Vec<char> = spaced.chars().collect();
        // For each end: the best score, and where its last piece starts.
        let mut to: Vec<(f32, usize)> = vec![(f32::NEG_INFINITY, 0); chars.len() + 1];
        to[0].0 = 0.0;
        for end in 1..=chars.len() {
            for start in end.saturating_sub(self.longest)..end {
                let piece: String = chars[start..end].iter().collect();
                // A character no piece covers stands alone, at a high price.
                let Some(s) = self.scores.get(&piece).copied().or((end - start == 1).then_some(-100.0)) else { continue };
                if to[start].0 + s > to[end].0 {
                    to[end] = (to[start].0 + s, start);
                }
            }
        }
        let mut out = Vec::new();
        let mut end = chars.len();
        while end > 0 {
            let start = to[end].1;
            out.push(chars[start..end].iter().collect());
            end = start;
        }
        out.reverse();
        out
    }
}

enum Value<'a> {
    Number(u64),
    Fixed(u32),
    Bytes(&'a [u8]),
}

fn varint(data: &mut &[u8]) -> Option<u64> {
    let mut out = 0;
    for shift in (0..64).step_by(7) {
        let (&b, rest) = data.split_first()?;
        *data = rest;
        out |= u64::from(b & 0x7F) << shift;
        if b < 0x80 {
            return Some(out);
        }
    }
    None
}

/// The next protocol-buffer field.
fn field<'a>(data: &mut &'a [u8]) -> Option<(u64, Value<'a>)> {
    let key = varint(data)?;
    let take = |data: &mut &'a [u8], n: usize| {
        let (a, b) = data.split_at_checked(n)?;
        *data = b;
        Some(a)
    };
    let value = match key & 7 {
        0 => Value::Number(varint(data)?),
        1 => {
            take(data, 8)?;
            Value::Number(0)
        }
        2 => {
            let n = usize::try_from(varint(data)?).ok()?;
            Value::Bytes(take(data, n)?)
        }
        5 => Value::Fixed(u32::from_le_bytes(take(data, 4)?.try_into().ok()?)),
        _ => return None,
    };
    Some((key >> 3, value))
}

/// The model only reads English; anything else would come out as nonsense.
fn looks_english(text: &str) -> bool {
    const COMMON: [&str; 40] = [
        "the", "you", "your", "is", "are", "was", "to", "of", "and", "for", "with", "have", "has", "new", "this", "that", "it", "we", "will", "can",
        "not", "what", "how", "hello", "hi", "hey", "please", "message", "sent", "from", "my", "be", "been", "just", "now", "ready", "update", "download", "failed", "complete",
    ];
    !text.contains(['ç', 'ğ', 'ı', 'ö', 'ş', 'ü', 'Ç', 'Ğ', 'İ', 'Ö', 'Ş', 'Ü']) && text.split(|c: char| !c.is_ascii_alphabetic()).any(|w| COMMON.contains(&w.to_ascii_lowercase().as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_english_is_translated() {
        assert!(looks_english("Your download is complete"));
        assert!(!looks_english("Yeni mesajınız var"));
        assert!(!looks_english("Anna"));
    }

    /// A tiny model of zeros: every score ties, so token 6 wins each step.
    #[test]
    fn the_decoding_loop_runs() {
        let config = read_config(br#"{"vocab_size":8,"decoder_vocab_size":8,"max_position_embeddings":256,"encoder_layers":1,"encoder_ffn_dim":8,"encoder_attention_heads":2,"decoder_layers":1,"decoder_ffn_dim":8,"decoder_attention_heads":2,"use_cache":true,"is_encoder_decoder":true,"activation_function":"relu","d_model":8,"decoder_start_token_id":7,"scale_embedding":true,"pad_token_id":7,"eos_token_id":0,"share_encoder_decoder_embeddings":true}"#).unwrap();
        let net = MTModel::new(&config, VarBuilder::zeros(DType::F32, &Device::Cpu)).unwrap();
        let spm = Pieces { scores: HashMap::from([("a".to_string(), -1.0)]), longest: 1 };
        let words = HashMap::from([(6, "x".to_string())]);
        let mut model = Model { net, config, spm, ids: HashMap::new(), words, prefix: None };
        assert_eq!(model.translate("a a").unwrap(), "x".repeat(MOST_TOKENS));
        assert!(model.translate("a").is_ok());
    }

    #[test]
    fn pieces_are_read_and_the_best_cut_is_taken() {
        let mut data = Vec::new();
        for (p, s) in [("\u{2581}he", -2.0f32), ("llo", -2.0), ("\u{2581}hello", -3.0)] {
            let mut entry = vec![0x0A, p.len() as u8];
            entry.extend(p.bytes());
            entry.push(0x15);
            entry.extend(s.to_le_bytes());
            data.extend([0x0A, entry.len() as u8]);
            data.extend(entry);
        }
        let spm = Pieces::parse(&data).unwrap();
        assert_eq!(spm.split("hello"), ["\u{2581}hello"]);
        assert_eq!(best(&[1.0, 9.0, 3.0], 1), 2);
    }
}
