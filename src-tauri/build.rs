use std::{fs, path::Path};

fn main() {
    tauri_build::build();

    // Copy pwa/dist → src-tauri/pwa so it's available next to the binary
    let src = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("pwa")
        .join("dist");

    let dst = Path::new(env!("CARGO_MANIFEST_DIR")).join("pwa");

    if src.exists() {
        copy_dir(&src, &dst);
    }

    // Tell cargo to re-run if pwa/dist changes
    println!("cargo:rerun-if-changed=../pwa/dist");
}

fn copy_dir(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let ty = entry.file_type().unwrap();
        let dst_path = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir(&entry.path(), &dst_path);
        } else {
            fs::copy(entry.path(), dst_path).unwrap();
        }
    }
}
