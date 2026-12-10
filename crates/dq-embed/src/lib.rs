use anyhow::{Context, Result, bail};
use std::path::Path;

const MAGIC: &[u8; 4] = b"DQV1";

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end =
            self.at.checked_add(n).filter(|e| *e <= self.bytes.len()).context("truncated vector file")?;
        let out = &self.bytes[self.at..end];
        self.at = end;
        Ok(out)
    }

    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }
}

pub trait Embedder: Send + Sync {
    fn id(&self) -> &str;
    fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>>;
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ModelSpec {
    pub repo: String,
    pub revision: String,
}

impl ModelSpec {
    pub fn new(repo: &str, revision: &str) -> Self {
        Self { repo: repo.into(), revision: revision.into() }
    }

    pub fn dir_name(&self) -> String {
        format!("{}@{}", self.repo.replace('/', "--"), &self.revision[..self.revision.len().min(12)])
    }
}

pub const MODEL_FILES: [&str; 3] = ["config.json", "tokenizer.json", "model.safetensors"];

pub fn known_models() -> Vec<ModelSpec> {
    vec![
        ModelSpec::new("minishlab/potion-retrieval-32M", "6fc8051fab2a1e0ee76689cf08c853792ac285e7"),
        ModelSpec::new("minishlab/potion-base-8M", "bf8b056651a2c21b8d2565580b8569da283cab23"),
    ]
}

pub fn default_model() -> ModelSpec {
    known_models().remove(0)
}

pub struct Model2Vec {
    id: String,
    model: model2vec_rs::model::StaticModel,
}

impl Model2Vec {
    pub fn load(spec: &ModelSpec, dir: &Path) -> Result<Self> {
        let read = |f: &str| std::fs::read(dir.join(f)).with_context(|| format!("reading model file {f}"));
        let model = model2vec_rs::model::StaticModel::from_bytes(
            read("tokenizer.json")?,
            read("model.safetensors")?,
            read("config.json")?,
            Some(true),
        )
        .context("loading the embedding model")?;
        Ok(Self { id: spec.repo.clone(), model })
    }
}

impl Embedder for Model2Vec {
    fn id(&self) -> &str {
        &self.id
    }

    fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>> {
        Ok(self.model.encode(texts))
    }
}

pub struct Vectors {
    pub dim: usize,
    pub ids: Vec<String>,
    scales: Vec<f32>,
    data: Vec<i8>,
}

impl Vectors {
    pub fn new(dim: usize) -> Self {
        Self { dim, ids: vec![], scales: vec![], data: vec![] }
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn push(&mut self, id: &str, vector: &[f32]) {
        let max = vector.iter().fold(0f32, |m, x| m.max(x.abs()));
        let scale = if max > 0.0 { max / 127.0 } else { 1.0 };
        self.ids.push(id.to_string());
        self.scales.push(scale);
        self.data
            .extend(vector.iter().take(self.dim).map(|x| (x / scale).round().clamp(-127.0, 127.0) as i8));
        self.data.resize(self.ids.len() * self.dim, 0);
    }

    pub fn search(&self, query: &[f32], k: usize) -> Vec<(String, f32)> {
        if k == 0 || self.is_empty() {
            return vec![];
        }
        let mut scored: Vec<(usize, f32)> = self
            .data
            .chunks_exact(self.dim)
            .zip(&self.scales)
            .enumerate()
            .map(|(i, (row, scale))| {
                (i, row.iter().zip(query).map(|(a, b)| *a as f32 * b).sum::<f32>() * scale)
            })
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        scored.truncate(k);
        scored.into_iter().map(|(i, s)| (self.ids[i].clone(), s)).collect()
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let mut out = Vec::with_capacity(16 + self.data.len() + self.ids.len() * 40);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&(self.dim as u32).to_le_bytes());
        out.extend_from_slice(&(self.ids.len() as u32).to_le_bytes());
        for (i, id) in self.ids.iter().enumerate() {
            out.extend_from_slice(&(id.len() as u16).to_le_bytes());
            out.extend_from_slice(id.as_bytes());
            out.extend_from_slice(&self.scales[i].to_le_bytes());
            out.extend(self.data[i * self.dim..(i + 1) * self.dim].iter().map(|b| *b as u8));
        }
        std::fs::write(path, out).with_context(|| format!("writing {}", path.display()))
    }

    pub fn load(path: &Path) -> Result<Self> {
        let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
        let mut r = Reader { bytes: &bytes, at: 0 };
        if r.take(4)? != MAGIC {
            bail!("{} is not a dq vector file", path.display());
        }
        let dim = r.u32()? as usize;
        let n = r.u32()? as usize;
        let mut vs = Vectors {
            dim,
            ids: Vec::with_capacity(n),
            scales: Vec::with_capacity(n),
            data: Vec::with_capacity(n * dim),
        };
        for _ in 0..n {
            let len = u16::from_le_bytes(r.take(2)?.try_into()?) as usize;
            vs.ids.push(String::from_utf8(r.take(len)?.to_vec())?);
            vs.scales.push(f32::from_le_bytes(r.take(4)?.try_into()?));
            vs.data.extend(r.take(dim)?.iter().map(|b| *b as i8));
        }
        Ok(vs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(v: &[f32]) -> Vec<f32> {
        let n = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        v.iter().map(|x| x / n).collect()
    }

    #[test]
    fn search_ranks_by_cosine_similarity() {
        let mut vs = Vectors::new(3);
        vs.push("x", &unit(&[1.0, 0.0, 0.0]));
        vs.push("xy", &unit(&[1.0, 1.0, 0.0]));
        vs.push("z", &unit(&[0.0, 0.0, 1.0]));
        let hits = vs.search(&unit(&[1.0, 0.2, 0.0]), 2);
        let ids: Vec<_> = hits.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["x", "xy"]);
        assert!(hits[0].1 > hits[1].1);
        assert!((hits[0].1 - 0.98).abs() < 0.02, "{hits:?}");
    }

    #[test]
    fn empty_store_and_zero_k_return_nothing() {
        let vs = Vectors::new(3);
        assert!(vs.search(&[1.0, 0.0, 0.0], 5).is_empty());
        let mut vs = Vectors::new(3);
        vs.push("a", &[1.0, 0.0, 0.0]);
        assert!(vs.search(&[1.0, 0.0, 0.0], 0).is_empty());
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = std::env::temp_dir().join(format!("dq-embed-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("v.bin");
        let mut vs = Vectors::new(4);
        vs.push("a1", &unit(&[0.1, 0.9, -0.3, 0.0]));
        vs.push("b2", &unit(&[-0.5, 0.2, 0.7, 0.1]));
        vs.save(&path).unwrap();
        let back = Vectors::load(&path).unwrap();
        assert_eq!(back.dim, 4);
        assert_eq!(back.ids, ["a1", "b2"]);
        let q = unit(&[-0.5, 0.2, 0.7, 0.1]);
        assert_eq!(back.search(&q, 1)[0].0, "b2");
        assert!((back.search(&q, 1)[0].1 - 1.0).abs() < 0.02);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    #[ignore = "needs a downloaded model: DQ_TEST_MODEL_DIR=<dir with config.json, tokenizer.json, model.safetensors>"]
    fn real_model_puts_related_text_closer() {
        let dir = std::env::var("DQ_TEST_MODEL_DIR").unwrap();
        let m = Model2Vec::load(&default_model(), Path::new(&dir)).unwrap();
        let v = m
            .embed(&[
                "remove the last element of a vector".into(),
                "Vec::pop removes the last item".into(),
                "open a TCP socket".into(),
            ])
            .unwrap();
        let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
        assert!(dot(&v[0], &v[1]) > dot(&v[0], &v[2]));
    }

    #[test]
    fn model_dir_names_are_safe() {
        assert_eq!(default_model().dir_name(), "minishlab--potion-retrieval-32M@6fc8051fab2a");
    }

    #[test]
    fn quantized_store_is_small() {
        let mut vs = Vectors::new(512);
        vs.push("a", &unit(&vec![0.3; 512]));
        assert_eq!(vs.data.len(), 512);
    }
}
