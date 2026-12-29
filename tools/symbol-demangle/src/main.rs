//! Analysis utility; this is not recovered Delta source.
use std::io::{self, BufRead, BufWriter, Write};

fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let line = line?;
        let symbol = line.trim();
        match rustc_demangle::try_demangle(symbol) {
            Ok(value) => writeln!(out, "{value:#}")?,
            Err(_) => writeln!(out, "{symbol}")?,
        }
    }
    out.flush()
}
