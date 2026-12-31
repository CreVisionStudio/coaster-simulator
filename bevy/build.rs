use std::{env, fs, io::Read, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("android") {
        return;
    }
    println!("cargo:rerun-if-changed=data");
    let mut entries = Vec::new();
    let mut buf = vec![0; 256 * 1024];
    for dir in ["data", "data/people", "data/sound"] {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if !path.is_file() || path.file_name().unwrap().to_str().unwrap().starts_with('.') {
                continue;
            }
            let mut file = fs::File::open(&path).unwrap();
            let mut hash = blake3::Hasher::new();
            loop {
                let n = file.read(&mut buf).unwrap();
                if n == 0 {
                    break;
                }
                hash.update(&buf[..n]);
            }
            let name = path.to_str().unwrap().replace('\\', "/");
            entries.push(format!(
                "({name:?}, {}, {:?}),",
                file.metadata().unwrap().len(),
                hash.finalize().as_bytes()
            ));
        }
    }
    entries.sort();
    assert!(!entries.is_empty());
    fs::write(
        Path::new(&env::var_os("OUT_DIR").unwrap()).join("android_assets.rs"),
        format!("&[{}]", entries.join("\n")),
    )
    .unwrap();
}
