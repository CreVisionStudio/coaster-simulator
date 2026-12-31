//! Install packaged data only. Save files live outside this cache.
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};

fn install<R: Read>(
    dest: &Path,
    size: u64,
    digest: &[u8; 32],
    open: impl FnOnce() -> io::Result<R>,
) -> io::Result<()> {
    let stamp = dest.with_added_extension("installed");
    if fs::metadata(dest).is_ok_and(|m| m.is_file() && m.len() == size)
        && fs::read(&stamp).is_ok_and(|b| b == digest)
    {
        return Ok(());
    }
    let mut asset = open()?;
    let temp = dest.with_added_extension("pending");
    let result = (|| {
        let mut file = fs::File::create(&temp)?;
        let mut hash = blake3::Hasher::new();
        let mut buf = vec![0; 128 * 1024];
        let mut total = 0;
        loop {
            let n = asset.read(&mut buf)?;
            if n == 0 {
                break;
            }
            file.write_all(&buf[..n])?;
            hash.update(&buf[..n]);
            total += n as u64;
        }
        if total != size || hash.finalize().as_bytes() != digest {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "incomplete or corrupt APK asset",
            ));
        }
        file.sync_all()?;
        drop(file);
        // Invalidate the old version first, including on an interrupted downgrade.
        fs::write(&stamp, [])?;
        fs::rename(&temp, dest)?;
        fs::write(&stamp, digest)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

#[cfg(target_os = "android")]
pub fn extract() -> io::Result<()> {
    let app = bevy_android::ANDROID_APP
        .get()
        .ok_or_else(|| io::Error::other("Android app unavailable"))?;
    let base = app
        .internal_data_path()
        .ok_or_else(|| io::Error::other("no internal storage"))?;
    let manager = app.asset_manager();
    let entries: &[(&str, u64, [u8; 32])] =
        include!(concat!(env!("OUT_DIR"), "/android_assets.rs"));
    for dir in ["data/people", "data/sound"] {
        fs::create_dir_all(base.join(dir))?;
    }
    for &(name, size, digest) in entries {
        install(&base.join(name), size, &digest, || {
            let path = std::ffi::CString::new(name)?;
            manager
                .open(&path)
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, name))
        })
        .map_err(|e| io::Error::new(e.kind(), format!("{name}: {e}")))?;
    }
    std::env::set_current_dir(&base)?;
    // SAFETY: called before the game starts worker threads.
    unsafe { std::env::set_var("XDG_DATA_HOME", &base) };
    Ok(())
}

#[test]
fn interrupted_upgrade_preserves_old_file_and_retries() -> io::Result<()> {
    let root = std::env::temp_dir().join(format!("coaster-install-{}", std::process::id()));
    fs::create_dir(&root)?;
    let dest = root.join("park.bin");
    let save = root.join("save.json");
    fs::write(&save, b"progress")?;
    let old = blake3::hash(b"old");
    let new = blake3::hash(b"new");
    install(&dest, 3, old.as_bytes(), || Ok(&b"old"[..]))?;
    for broken in [&b"n"[..], &b"bad"[..]] {
        let error = install(&dest, 3, new.as_bytes(), || Ok(broken)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(fs::read(&dest)?, b"old");
        assert!(!dest.with_added_extension("pending").exists());
    }
    install(&dest, 3, new.as_bytes(), || Ok(&b"new"[..]))?;
    assert_eq!(fs::read(&dest)?, b"new");
    install(&dest, 3, new.as_bytes(), || -> io::Result<&[u8]> {
        panic!("warm launch copied an unchanged file")
    })?;
    fs::write(&dest, b"n")?;
    install(&dest, 3, new.as_bytes(), || Ok(&b"new"[..]))?;
    assert_eq!(fs::read(&dest)?, b"new");
    install(
        &root.join("speed1.txt"),
        0,
        blake3::hash(b"").as_bytes(),
        || Ok(io::empty()),
    )?;
    assert_eq!(fs::read(&save)?, b"progress");
    fs::remove_dir_all(root)
}
