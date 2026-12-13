fn main() {
    // 同梱するランチャー本体の置き場（scripts/build.mjs の stubs が中身を作る）。
    // target/ は Syncthing の対象外なので、mac と Windows の本体が互いを上書きしない。
    // 本体を作る前でも `cargo test` が通るように、置き場だけ用意する
    let stubs = std::path::Path::new("../../target/stubs");
    std::fs::create_dir_all(stubs).expect("target/stubs を作れない");
    let readme = stubs.join("README.txt");
    if !readme.exists() {
        std::fs::write(readme, "生成ツールに同梱するランチャー本体の置き場\n").expect("README.txt を書けない");
    }
    tauri_build::build()
}
