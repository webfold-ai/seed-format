//! `.seed` persistence of [`CountLM`] — the sealed, compressed file form of a count model.
//!
//! Moved from `modelfold::countlm` (where these were `CountLM::{save, seed_bytes, seed_len, load,
//! load_checked, from_seed_bytes, from_seed_bytes_checked}`). The model itself lives in
//! `apeiron::learn::count`; apeiron cannot depend on the codec, so the wrapper — `HTCK2` magic, the
//! `wirefold::codec` stream of the model's [`CountLM::seed_payload`], then the FNV-1a 64 trailer
//! ([`crate::integrity`]) — lives here, beside the other `.seed` code. The bytes written are exactly the
//! bytes `CountLM::save` wrote.

use crate::integrity::{invalid, unseal, Integrity};
use apeiron::learn::count::CountLM;

/// Magic of the sealed `.seed`: `HTCK2`, then the codec stream, then the FNV-1a 64 trailer. An old bare codec
/// stream opens with its face tag (0, 1 or 2), never `H` = 0x48, so a new file is never mistaken for an old one.
const SEED_MAGIC: &[u8] = b"HTCK2";

/// The decompressed length a codec stream declares, read off its header WITHOUT decoding it: the stream is
/// `[face tag][body]`, a `lz`/`hybrid` body (tags 1, 2) opens with its length as an LEB128 varint, and a `cm`
/// body (tag 0) is `[chunk count][chunk lengths][chunks]` with each chunk opening with its own length. `None`
/// for anything else, so a codec whose framing changes fails closed (the old-seed tests catch that at once).
fn declared_len(stream: &[u8]) -> Option<u64> {
    fn varint(b: &[u8], p: &mut usize) -> Option<u64> {
        let mut v = 0u64;
        for i in 0..10 {
            let x = *b.get(*p)?;
            *p += 1;
            v |= u64::from(x & 0x7f) << (7 * i);
            if x & 0x80 == 0 {
                return Some(v);
            }
        }
        None
    }
    let (&face, body) = stream.split_first()?;
    let mut p = 0usize;
    match face {
        1 | 2 => varint(body, &mut p),
        0 => {
            let nch = varint(body, &mut p)?;
            if nch == 0 || nch > 4096 {
                return None;
            }
            let lens = (0..nch)
                .map(|_| varint(body, &mut p))
                .collect::<Option<Vec<u64>>>()?;
            let mut total = 0u64;
            for l in lens {
                let end = p.checked_add(usize::try_from(l).ok()?)?;
                let mut q = 0usize;
                total = total.checked_add(varint(body.get(p..end)?, &mut q)?)?;
                p = end;
            }
            Some(total)
        }
        _ => None,
    }
}

/// Run the codec on `stream`, bounding what it may allocate and turning a decoder panic into an `Err`. The
/// decompressed length the stream declares ([`declared_len`]) is checked first and refused when implausible
/// (below one header, or beyond 256x the compressed size plus 64 KiB of slack).
fn decode_seed(stream: &[u8]) -> std::io::Result<Vec<u8>> {
    let bad = |m: &str| std::io::Error::new(std::io::ErrorKind::InvalidData, m.to_string());
    let cap = (stream.len() as u64)
        .saturating_mul(256)
        .saturating_add(1 << 16);
    match declared_len(stream) {
        Some(n) if (16..=cap).contains(&n) => {}
        _ => {
            return Err(bad(
                "bad .seed: implausible declared length (not a codec stream)",
            ))
        }
    }
    std::panic::catch_unwind(|| wirefold::codec::decompress(stream))
        .map_err(|_| bad("bad .seed: the codec stream is corrupt"))
}

/// The `.seed` bytes — exactly what [`save`] writes, built in memory and never touching the disk, so a
/// model's own code length is measurable in a search loop. Layout: `HTCK2` magic, the codec stream of the
/// payload, then an FNV-1a 64 trailer of every preceding byte ([`crate::integrity`]); [`from_seed_bytes`]
/// verifies it before it decompresses anything. Files written before the trailer existed are the bare
/// codec stream and still load, reported as [`Integrity::Unchecked`].
pub fn seed_bytes(lm: &CountLM) -> Vec<u8> {
    let mut out = SEED_MAGIC.to_vec();
    out.extend_from_slice(&wirefold::codec::compress(&lm.seed_payload()));
    crate::integrity::seal(&mut out);
    out
}

/// Serialize the trained counts to a `.seed` file: [`seed_bytes`] written to `path`.
pub fn save(lm: &CountLM, path: &str) -> std::io::Result<()> {
    std::fs::write(path, seed_bytes(lm))
}

/// The model's **true code length**: the compressed `.seed` size in bytes, the exact `bits(M)` term of
/// the free energy. Costs one collapse per call, so it is the accept-gate figure, not the inner-loop one.
pub fn seed_len(lm: &CountLM) -> usize {
    // magic + codec stream + trailer: the length of the file `save` writes
    SEED_MAGIC.len() + wirefold::codec::compress(&lm.seed_payload()).len() + 8
}

/// Load a `.seed` written by [`save`] (decompress the collapse, replay the counts).
pub fn load(path: &str) -> std::io::Result<CountLM> {
    from_seed_bytes(&std::fs::read(path)?)
}

/// [`load`] that also reports whether the bytes were verified against a trailer ([`Integrity::Verified`])
/// or came from an old file that has none ([`Integrity::Unchecked`]).
pub fn load_checked(path: &str) -> std::io::Result<(CountLM, Integrity)> {
    from_seed_bytes_checked(&std::fs::read(path)?)
}

/// The inverse of [`seed_bytes`] — parse a `.seed` already in memory (a caller holding the model in a
/// content-addressed store, or receiving one over a wire, has the bytes and no path).
pub fn from_seed_bytes(bytes: &[u8]) -> std::io::Result<CountLM> {
    from_seed_bytes_checked(bytes).map(|(lm, _)| lm)
}

/// [`from_seed_bytes`] plus the [`Integrity`] verdict. Never panics and never allocates more than the
/// input backs, whatever the input: a new-format (`HTCK2`) seed has its trailer checked BEFORE the codec
/// runs, so a damaged one is an `Err` and the decoder never sees it. An old seed (the bare codec stream)
/// cannot be verified; its declared length is bounded, a decoder panic is caught and reported, and the
/// payload's entry count is checked against the bytes present before anything is sized from it.
pub fn from_seed_bytes_checked(bytes: &[u8]) -> std::io::Result<(CountLM, Integrity)> {
    let (payload, how) = if bytes.starts_with(SEED_MAGIC) {
        let body = unseal(bytes, "HTCK2 .seed").map_err(invalid)?;
        (decode_seed(&body[SEED_MAGIC.len()..])?, Integrity::Verified)
    } else {
        (decode_seed(bytes)?, Integrity::Unchecked)
    };
    Ok((CountLM::from_seed_payload(&payload).map_err(invalid)?, how))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `.seed` collapse round-trips losslessly and compresses (the lossless face of `x=B/U`).
    #[test]
    fn seed_roundtrip() {
        let mut lm = CountLM::new(4);
        for _ in 0..40 {
            lm.fold(b"the cat sat on the mat, the cat sat again and again; ");
        }
        let path = std::env::temp_dir().join(format!("httest_countlm_{}.seed", std::process::id()));
        let p = path.to_str().unwrap();
        save(&lm, p).unwrap();
        let loaded = load(p).unwrap();
        assert_eq!(
            loaded.signature(),
            lm.signature(),
            "load(save(m)) is identical"
        );
        // the .seed is the collapse, not a raw dump: it is smaller than the raw payload.
        let raw = lm.seed_payload().len();
        let sealed = std::fs::metadata(p).unwrap().len() as usize;
        assert!(
            sealed < raw,
            "the .seed collapses ({sealed} B) below the raw dump ({raw} B)"
        );
        std::fs::remove_file(p).ok();
    }

    /// A small trained byte model for the `.seed` hardening tests.
    fn seed_model() -> CountLM {
        let mut m = CountLM::new(3);
        m.fold(b"abracadabra the cat sat on the mat, the cat sat; abracadabra again");
        m
    }

    /// Whether two models hold identical counts (the group inverse cancels every key).
    fn same_counts(a: &CountLM, b: &CountLM) -> bool {
        let mut d = a.clone();
        d.unfold(b);
        d.signature() == (0, 0) && a.signature() == b.signature() && a.order() == b.order()
    }

    /// A new `.seed` round-trips as `Verified`; cut at every offset it is an `Err` and never a panic; and a
    /// flipped byte anywhere in it (magic, codec stream or trailer) is an `Err`, never a different model.
    #[test]
    fn seed_truncation_and_flips_are_errors() {
        let m = seed_model();
        let b = seed_bytes(&m);
        assert!(b.starts_with(SEED_MAGIC));
        let (back, how) = from_seed_bytes_checked(&b).unwrap();
        assert_eq!(how, Integrity::Verified);
        assert!(same_counts(&m, &back));
        for cut in 0..b.len() {
            let r = std::panic::catch_unwind(|| from_seed_bytes(&b[..cut]).is_err());
            assert_eq!(
                r.ok(),
                Some(true),
                "truncation at {cut} must be an Err, not a panic"
            );
        }
        for i in 0..b.len() {
            for bit in [0x01u8, 0x80] {
                let mut bad = b.clone();
                bad[i] ^= bit;
                let r = std::panic::catch_unwind(|| from_seed_bytes(&bad).is_err());
                assert_eq!(
                    r.ok(),
                    Some(true),
                    "flip of bit {bit:#x} at {i} must be an Err"
                );
            }
        }
    }

    /// An old `.seed` (the bare codec stream, no trailer) loads exactly as before and says it is unchecked;
    /// cut at every offset it never panics (a cut that leaves a decodable stream is an `Err` on the payload
    /// length, or loads a model, but it cannot panic or over-allocate).
    #[test]
    fn old_seed_loads_unchecked_and_truncation_never_panics() {
        let m = seed_model();
        let old = wirefold::codec::compress(&m.seed_payload());
        let (back, how) = from_seed_bytes_checked(&old).unwrap();
        assert_eq!(how, Integrity::Unchecked);
        assert!(same_counts(&m, &back));
        for cut in 0..old.len() {
            let r = std::panic::catch_unwind(|| from_seed_bytes(&old[..cut]).is_ok());
            assert!(r.is_ok(), "old seed cut at {cut} panicked");
        }
        assert!(from_seed_bytes(&[0xff; 12]).is_err());
        assert!(from_seed_bytes(&[]).is_err());
    }

    /// The payload parser refuses what the bytes cannot back: an entry count far beyond the data (which used
    /// to size a table from it), an out-of-range order, and an out-of-range entry, in a sealed seed that
    /// passes the checksum.
    #[test]
    fn seed_payload_counts_and_ranges_are_validated() {
        let seal = |payload: &[u8]| {
            let mut out = SEED_MAGIC.to_vec();
            out.extend_from_slice(&wirefold::codec::compress(payload));
            crate::integrity::seal(&mut out);
            out
        };
        let mut p = seed_model().seed_payload();
        assert!(from_seed_bytes(&seal(&p)).is_ok());
        let mut huge = p.clone();
        huge[8..16].copy_from_slice(&u64::MAX.to_le_bytes());
        let e = from_seed_bytes(&seal(&huge))
            .err()
            .expect("a huge entry count");
        assert!(e.to_string().contains("entry count"), "{e}");
        let mut order0 = p.clone();
        order0[7] = 0;
        assert!(from_seed_bytes(&seal(&order0)).is_err());
        order0[7] = 200;
        assert!(from_seed_bytes(&seal(&order0)).is_err());
        p[16] = 0; // first entry's order byte
        assert!(from_seed_bytes(&seal(&p)).is_err());
    }
}
