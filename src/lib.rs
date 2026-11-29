//! Seed — the model checkpoint format (storage = execution).
//!
//! Replaces `.safetensors` + `hf-hub` downloads. A `.seed` is sealed once (from an HF
//! checkpoint, a `.cfg`/`.sidx` pair, or the B/U accumulator fold), then loaded directly — no
//! safetensors parse, no hub round-trip, no Python.
//!
//! ## The format
//! A `.seed` is a flat binary: `[header][tensor_table][tokenizer]`
//! - `header`: magic + version + n_tensors + vocab_size + order
//! - `tensor_table`: each tensor is `[name_len][name][ndims][shape...][dtype][data_len][data]`
//! - `tokenizer`: the n-gram counter from `model::Tokenizer`, serialized
//!
//! ## The faces it is defined against
//! - **NB/Set** = the tensor name set (which layers exist — presence)
//! - **B/Map** = the tensor map (name → bytes — the weight data, replace)
//! - **B/U** = the fold (the seed IS the fold's result — the accumulator's final state)
//! - **self** = the inference (the seed loaded + the fold over input — storage = execution)

// Companion format code moved here from webfold-ai/modelfold (see its MOVES.md): the truncation/
// corruption defence the persisted formats share, the dependency-free safetensors reader, and the
// peregrine<->lorelake checkpoint adapter.
pub mod checkpoint;
pub mod countlm;
// The persisted-format defence lives in apeiron (the count table needs it too); same paths here.
pub use apeiron::format::integrity;
pub mod safetensors;

use wirefold::Table as Store;
use std::io::{self, Read, Write};

/// Upper bound on any single untrusted length field (`name_len`, `ndims`, `data_len`)
/// read from a `.seed` file before allocating a buffer of that size. Real tensors and
/// names never come close to this; it exists to reject a malformed or malicious file
/// claiming an absurd length before we hand it to the allocator.
const MAX_REASONABLE_ALLOC: usize = 64 * 1024 * 1024 * 1024; // 64 GiB

fn check_alloc_len(len: usize, what: &str) -> io::Result<()> {
    if len > MAX_REASONABLE_ALLOC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{what} length {len} exceeds sane maximum ({MAX_REASONABLE_ALLOC} bytes)"),
        ));
    }
    Ok(())
}

// The eight bytes the format was born with. They are part of every sealed checkpoint in
// existence, so they are NOT renamed: changing them would invalidate all of them. A new magic
// belongs to a version 2 of the format, not to a doc edit.
const SEED_MAGIC: &[u8; 8] = b"BEDROCK\0";
const SEED_VERSION: u32 = 1;

/// A tensor in the seed — name + shape + dtype + raw bytes.
#[derive(Clone, Debug)]
pub struct Tensor {
    pub name: String,
    pub shape: Vec<usize>,
    pub dtype: DType,
    pub data: Vec<u8>,
}

/// The data type of a tensor's elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DType {
    F32 = 0,
    F16 = 1,
    BF16 = 2,
    I64 = 3,
    I32 = 4,
    U8 = 5,
}

impl DType {
    pub fn size_bytes(self) -> usize {
        match self {
            DType::F32 | DType::I32 => 4,
            DType::F16 | DType::BF16 => 2,
            DType::I64 => 8,
            DType::U8 => 1,
        }
    }

    fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(DType::F32),
            1 => Some(DType::F16),
            2 => Some(DType::BF16),
            3 => Some(DType::I64),
            4 => Some(DType::I32),
            5 => Some(DType::U8),
            _ => None,
        }
    }
}

/// A seed — the sealed model checkpoint. Storage = execution: load it, then fold input through it.
pub struct Seed {
    pub tensors: Store<String, Tensor>,
    pub vocab_size: u32,
    pub order: u32,
}

impl Seed {
    /// Create an empty seed.
    pub fn new() -> Self {
        Seed {
            tensors: Store::new(),
            vocab_size: 0,
            order: 0,
        }
    }

    /// Add a tensor to the seed.
    pub fn add_tensor(&mut self, tensor: Tensor) {
        self.tensors.put(tensor.name.clone(), tensor);
    }

    /// Get a tensor by name.
    pub fn get(&self, name: &str) -> Option<&Tensor> {
        self.tensors.get(&name.to_string())
    }

    /// Number of tensors in the seed.
    pub fn len(&self) -> usize {
        self.tensors.iter().count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Serialize the seed to a writer (the `.seed` file format).
    pub fn write(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(SEED_MAGIC)?;
        w.write_all(&SEED_VERSION.to_le_bytes())?;
        let n_tensors = self.len() as u32;
        w.write_all(&n_tensors.to_le_bytes())?;
        w.write_all(&self.vocab_size.to_le_bytes())?;
        w.write_all(&self.order.to_le_bytes())?;
        for (_, tensor) in self.tensors.iter() {
            write_tensor(w, tensor)?;
        }
        Ok(())
    }

    /// Deserialize a seed from a reader.
    pub fn read(r: &mut impl Read) -> io::Result<Self> {
        let mut magic = [0u8; 8];
        r.read_exact(&mut magic)?;
        if &magic != SEED_MAGIC {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "bad seed magic"));
        }
        let mut buf4 = [0u8; 4];
        r.read_exact(&mut buf4)?;
        let version = u32::from_le_bytes(buf4);
        if version != SEED_VERSION {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unsupported seed version {version}"),
            ));
        }
        r.read_exact(&mut buf4)?;
        let n_tensors = u32::from_le_bytes(buf4);
        r.read_exact(&mut buf4)?;
        let vocab_size = u32::from_le_bytes(buf4);
        r.read_exact(&mut buf4)?;
        let order = u32::from_le_bytes(buf4);

        let mut seed = Seed {
            tensors: Store::new(),
            vocab_size,
            order,
        };
        for _ in 0..n_tensors {
            let tensor = read_tensor(r)?;
            seed.tensors.put(tensor.name.clone(), tensor);
        }
        Ok(seed)
    }

    /// Load a seed from a file path.
    pub fn load(path: &str) -> io::Result<Self> {
        let mut file = std::fs::File::open(path)?;
        Self::read(&mut file)
    }

    /// Save the seed to a file path.
    pub fn save(&self, path: &str) -> io::Result<()> {
        let mut file = std::fs::File::create(path)?;
        self.write(&mut file)
    }
}

impl Default for Seed {
    fn default() -> Self {
        Self::new()
    }
}

fn write_tensor(w: &mut impl Write, t: &Tensor) -> io::Result<()> {
    let name_bytes = t.name.as_bytes();
    w.write_all(&(name_bytes.len() as u32).to_le_bytes())?;
    w.write_all(name_bytes)?;
    w.write_all(&(t.shape.len() as u32).to_le_bytes())?;
    for &dim in &t.shape {
        w.write_all(&(dim as u64).to_le_bytes())?;
    }
    w.write_all(&[t.dtype as u8])?;
    w.write_all(&(t.data.len() as u64).to_le_bytes())?;
    w.write_all(&t.data)?;
    Ok(())
}

fn read_tensor(r: &mut impl Read) -> io::Result<Tensor> {
    let mut buf4 = [0u8; 4];
    r.read_exact(&mut buf4)?;
    let name_len = u32::from_le_bytes(buf4) as usize;
    check_alloc_len(name_len, "tensor name")?;
    let mut name_buf = vec![0u8; name_len];
    r.read_exact(&mut name_buf)?;
    let name = String::from_utf8_lossy(&name_buf).into_owned();

    r.read_exact(&mut buf4)?;
    let ndims = u32::from_le_bytes(buf4) as usize;
    check_alloc_len(
        ndims.saturating_mul(std::mem::size_of::<u64>()),
        "tensor shape",
    )?;
    let mut shape = Vec::with_capacity(ndims);
    for _ in 0..ndims {
        let mut buf8 = [0u8; 8];
        r.read_exact(&mut buf8)?;
        shape.push(u64::from_le_bytes(buf8) as usize);
    }

    let mut dtype_buf = [0u8; 1];
    r.read_exact(&mut dtype_buf)?;
    let dtype = DType::from_u8(dtype_buf[0])
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "bad dtype"))?;

    let mut buf8 = [0u8; 8];
    r.read_exact(&mut buf8)?;
    let data_len = u64::from_le_bytes(buf8) as usize;
    check_alloc_len(data_len, "tensor data")?;
    let mut data = vec![0u8; data_len];
    r.read_exact(&mut data)?;

    Ok(Tensor {
        name,
        shape,
        dtype,
        data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_round_trips() {
        let mut seed = Seed::new();
        seed.vocab_size = 32000;
        seed.order = 3;
        seed.add_tensor(Tensor {
            name: "embedding.weight".to_string(),
            shape: vec![32000, 768],
            dtype: DType::F32,
            data: vec![0u8; 4],
        });
        seed.add_tensor(Tensor {
            name: "lm_head.weight".to_string(),
            shape: vec![768, 32000],
            dtype: DType::BF16,
            data: vec![0u8; 2],
        });

        let mut buf = Vec::new();
        seed.write(&mut buf).unwrap();
        let loaded = Seed::read(&mut &buf[..]).unwrap();

        assert_eq!(loaded.vocab_size, 32000);
        assert_eq!(loaded.order, 3);
        assert_eq!(loaded.len(), 2);
        let emb = loaded.get("embedding.weight").unwrap();
        assert_eq!(emb.shape, vec![32000, 768]);
        assert_eq!(emb.dtype, DType::F32);
        let lm_head = loaded.get("lm_head.weight").unwrap();
        assert_eq!(lm_head.dtype, DType::BF16);
    }

    #[test]
    fn rejects_absurd_tensor_data_len_without_allocating() {
        // header (magic + version + n_tensors=1 + vocab_size + order), then a tensor
        // with a 0-length name, 0 dims, a valid dtype, and a claimed data_len far
        // beyond MAX_REASONABLE_ALLOC. Must error before attempting to allocate it.
        let mut buf = Vec::new();
        buf.extend_from_slice(SEED_MAGIC);
        buf.extend_from_slice(&SEED_VERSION.to_le_bytes());
        buf.extend_from_slice(&1u32.to_le_bytes()); // n_tensors
        buf.extend_from_slice(&0u32.to_le_bytes()); // vocab_size
        buf.extend_from_slice(&0u32.to_le_bytes()); // order
        buf.extend_from_slice(&0u32.to_le_bytes()); // name_len
        buf.extend_from_slice(&0u32.to_le_bytes()); // ndims
        buf.push(DType::F32 as u8);
        buf.extend_from_slice(&u64::MAX.to_le_bytes()); // data_len: absurd

        match Seed::read(&mut &buf[..]) {
            Err(e) => assert_eq!(e.kind(), io::ErrorKind::InvalidData),
            Ok(_) => panic!("expected an error for an absurd data_len"),
        }
    }

    #[test]
    fn dtype_size_bytes() {
        assert_eq!(DType::F32.size_bytes(), 4);
        assert_eq!(DType::BF16.size_bytes(), 2);
        assert_eq!(DType::I64.size_bytes(), 8);
        assert_eq!(DType::U8.size_bytes(), 1);
    }

    #[test]
    fn bad_magic_rejected() {
        let result = Seed::read(&mut &b"NOTASEED"[..]);
        assert!(result.is_err());
    }
}
