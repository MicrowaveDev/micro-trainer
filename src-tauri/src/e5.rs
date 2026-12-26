//! Only the pinned offline pack is supported. Never dlopen the selected path.
use mt_memora_client::Card;
use ort::environment::Environment;
use ort::{session::Session, value::Tensor};
use sha2::{Digest, Sha256};
use std::{fs, io::Read, path::Path};
use tokenizers::{Tokenizer, TruncationParams};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
// One ORT environment per application, retained across sessions. Its owner
// drops it before native library teardown even in a windowless session test.
pub type Runtime = std::sync::Arc<std::sync::Mutex<Option<Environment>>>;
fn environment(runtime: &Runtime, lib: &[u8]) -> Result<Environment> {
    let mut slot = runtime.lock().unwrap();
    if let Some(env) = slot.as_ref() {
        return Ok(env.clone());
    }
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    let temp = builder.tempdir()?;
    let path = temp.path().join("ort.dylib");
    fs::write(&path, lib)?;
    let env = ort::init_from(path)?.with_telemetry(false).build()?;
    *slot = Some(env.clone());
    Ok(env)
}
fn verified(path: &Path, hash: &str) -> Result<Vec<u8>> {
    if !path.is_file() {
        return Err("missing file".into());
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(200_000_000)
        .read_to_end(&mut bytes)?;
    if format!("{:x}", Sha256::digest(&bytes)) != hash {
        return Err("unrecognized file".into());
    }
    Ok(bytes)
}

pub struct Index {
    tokenizer: Tokenizer,
    session: Session,
    docs: Vec<(usize, Vec<f32>)>,
}
impl Index {
    pub fn load(root: &Path, cancel: &mt_audio::StopSignal, runtime: &Runtime) -> Result<Self> {
        let lib = verified(
            &root.join("ort.dylib"),
            "1bce2d05d778282c912e7fab6d5dfc5fa851f5797e8d0914a62d4adeb1d4d82b",
        )?;
        if cancel.requested() {
            return Err("cancelled".into());
        }
        let env = environment(runtime, &lib)?;
        let data = verified(
            &root.join("e5/tokenizer.json"),
            "0b44a9d7b51c3c62626640cda0e2c2f70fdacdc25bbbd68038369d14ebdf4c39",
        )?;
        if cancel.requested() {
            return Err("cancelled".into());
        }
        let mut tokenizer = Tokenizer::from_bytes(data)?;
        tokenizer
            .with_padding(None)
            .with_truncation(Some(TruncationParams {
                max_length: 512,
                ..Default::default()
            }))?;
        if cancel.requested() {
            return Err("cancelled".into());
        }
        let model = verified(
            &root.join("e5/onnx/model_quantized.onnx"),
            "f80102d3f2a1229f387d3c81909990d8945513e347b0eab049f7de3c6f98c193",
        )?;
        if cancel.requested() {
            return Err("cancelled".into());
        }
        let session = Session::builder(&env)?
            .with_intra_threads(2)
            .map_err(|_| "thread setup failed")?
            .commit_from_memory(&model)?;
        Ok(Self {
            tokenizer,
            session,
            docs: vec![],
        })
    }
    fn embed(&mut self, text: String) -> Result<Vec<f32>> {
        let tokens = self.tokenizer.encode(text, true)?;
        let n = tokens.len();
        let input = |ids: &[u32]| {
            Tensor::from_array((
                [1, n],
                ids.iter().map(|&x| i64::from(x)).collect::<Vec<_>>(),
            ))
        };
        let outputs = self.session.run(ort::inputs![
            "input_ids"=>input(tokens.get_ids())?,
            "token_type_ids"=>input(tokens.get_type_ids())?,
            "attention_mask"=>input(tokens.get_attention_mask())?
        ])?;
        let (_, hidden) = outputs[0].try_extract_tensor::<f32>()?;
        let mut v = vec![0f32; hidden.len() / n];
        for row in hidden.chunks_exact(v.len()) {
            for (x, y) in v.iter_mut().zip(row) {
                *x += y;
            }
        }
        let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        if !norm.is_finite() || norm == 0. {
            return Err("invalid embedding".into());
        }
        for x in &mut v {
            *x /= norm
        }
        Ok(v)
    }
    pub fn add(&mut self, id: usize, c: &Card) -> Result<()> {
        let v = self.embed(format!("passage: {} {}", c.question, c.answer))?;
        self.docs.push((id, v));
        Ok(())
    }
    pub fn search(&mut self, text: &str) -> Result<Vec<(usize, f64)>> {
        let q = self.embed(format!("query: {text}"))?;
        let mut hits: Vec<_> = self
            .docs
            .iter()
            .map(|(i, v)| (*i, v.iter().zip(&q).map(|(x, y)| x * y).sum::<f32>() as f64))
            .collect();
        hits.sort_by(|a, b| b.1.total_cmp(&a.1));
        hits.truncate(5);
        Ok(hits)
    }
}

#[test]
#[ignore = "requires the trusted local E5 pack"]
fn offline_rank() {
    // The rank test and the session integration test each own a runtime.
    // Isolate them even when both ignored tests are selected together.
    if std::env::var_os("MT_RANK_CHILD").is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "e5::offline_rank", "--ignored"])
            .env("MT_RANK_CHILD", "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let runtime = Runtime::default();
    let root = std::env::var("MT_E5_PACK").unwrap();
    let mut index = Index::load(Path::new(&root), &Default::default(), &runtime).unwrap();
    let cards = crate::session::fixture().cards;
    for (i, c) in cards.iter().take(6).enumerate() {
        index.add(i, c).unwrap()
    }
    let hits = index.search(&cards[0].question).unwrap();
    assert_eq!(hits.len(), 5);
    assert_eq!(hits[0].0, 0);
    assert!(hits[0].1 > 0.78);
}

#[test]
fn rejects_untrusted_pack_before_loading_code() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("ort.dylib"), b"synthetic").unwrap();
    let runtime = Runtime::default();
    assert!(Index::load(dir.path(), &Default::default(), &runtime).is_err());
    assert!(runtime.lock().unwrap().is_none());
}
