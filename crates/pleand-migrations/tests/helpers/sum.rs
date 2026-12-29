#![cfg(test)]

use sha2::{Digest, Sha256};

pub fn sum_that_fits(files: &[(&str, &[u8])]) -> String {
    let mut last = String::new();
    let mut lines = Vec::new();
    for (name, bytes) in files {
        let mut hash = Sha256::new();
        hash.update(format!("{last}\n{name}\n"));
        hash.update(bytes);
        let digits: Vec<String> = hash
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        last = digits.concat();
        lines.push(format!("{name} {last}\n"));
    }
    lines.concat()
}
