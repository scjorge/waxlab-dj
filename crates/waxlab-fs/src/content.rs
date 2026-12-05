//! Comparing two files byte for byte (reading only)

use crate::error::{FsError, FsResult};
use std::io::Read;
use std::path::Path;

/// Whether `a` and `b` hold the same bytes. Files of different sizes are told apart without
/// reading them.
pub fn same_content(a: &Path, b: &Path) -> FsResult<bool> {
    let len = |p: &Path| {
        std::fs::metadata(p)
            .map(|m| m.len())
            .map_err(|e| FsError::from_io(e, p))
    };
    if len(a)? != len(b)? {
        return Ok(false);
    }
    let open = |p: &Path| std::fs::File::open(p).map_err(|e| FsError::from_io(e, p));
    let (mut fa, mut fb) = (open(a)?, open(b)?);
    let (mut ba, mut bb) = (vec![0u8; 64 * 1024], vec![0u8; 64 * 1024]);
    loop {
        let na = read_full(&mut fa, &mut ba).map_err(|e| FsError::from_io(e, a))?;
        let nb = read_full(&mut fb, &mut bb).map_err(|e| FsError::from_io(e, b))?;
        if na != nb || ba[..na] != bb[..nb] {
            return Ok(false);
        }
        if na == 0 {
            return Ok(true);
        }
    }
}

/// Fill `buf` as far as the file goes (a short read is not the end)
fn read_full(f: &mut std::fs::File, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut filled = 0;
    while filled < buf.len() {
        match f.read(&mut buf[filled..])? {
            0 => break,
            n => filled += n,
        }
    }
    Ok(filled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_files_apart_by_size_and_by_bytes() {
        let d = tempfile::tempdir().unwrap();
        let w = |n: &str, data: &[u8]| {
            let p = d.path().join(n);
            std::fs::write(&p, data).unwrap();
            p
        };
        let big: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        let mut big_other = big.clone();
        big_other[150_000] ^= 1;
        let (a, a2, b, short) = (w("a", &big), w("a2", &big), w("b", &big_other), w("s", b"x"));
        assert!(same_content(&a, &a2).unwrap());
        assert!(!same_content(&a, &b).unwrap(), "same size, one byte differs");
        assert!(!same_content(&a, &short).unwrap());
        assert!(same_content(&a, &d.path().join("gone")).is_err());
    }
}
