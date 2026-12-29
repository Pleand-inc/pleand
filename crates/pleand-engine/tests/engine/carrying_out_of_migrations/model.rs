use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const MODEL: &str = "../../models/carrying-out.qnt";
const QUINT: &str = "../../node_modules/.bin/quint";
const CONFIGURATION_OF_TLC: &str = "../../models/tlc.json";

fn from_the_crate(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

pub fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    folder
}

pub fn quint(folder: &Path, act: &str, arguments: &[&str]) -> Output {
    Command::new(from_the_crate(QUINT))
        .arg(act)
        .arg(from_the_crate(MODEL))
        .args(arguments)
        .current_dir(folder)
        .output()
        .unwrap_or_else(|failure| {
            panic!("the tests need Quint: run `pnpm install` first ({failure})")
        })
}

pub fn shown(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

pub fn simulated(module: &str, invariant: &str) -> Output {
    quint(
        &folder(&format!("{module}_{invariant}")),
        "run",
        &[
            &format!("--main={module}"),
            &format!("--invariant={invariant}"),
            "--max-samples=20000",
            "--max-steps=40",
            "--seed=1",
        ],
    )
}

pub fn gone_through(module: &str) -> Output {
    let port = TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .unwrap()
        .port();
    let configuration = from_the_crate(CONFIGURATION_OF_TLC);
    quint(
        &folder(&format!("gone_through_{module}")),
        "verify",
        &[
            &format!("--main={module}"),
            "--invariant=safe",
            "--backend=tlc",
            &format!("--tlc-config={}", configuration.display()),
            &format!("--server-endpoint=localhost:{port}"),
        ],
    )
}
