use std::io::{self, Read, Write};
use std::process::ExitCode;

const HELP: &str = "\
kapsid: finds ID, IBAN and card numbers in text

Usage: kapsid [--mask] [FILE...]

Reads standard input when no file is given, or when the file is `-`.

  --mask         Print the text with labels such as [CARD] instead of listing findings
  -h, --help     Show this help
  -V, --version  Show the version

Exit code: 0 nothing found, 1 something found, 2 error.
With --mask, every successful run exits with 0.
";

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("kapsid: {error}");
            ExitCode::from(2)
        }
    }
}

fn run() -> io::Result<ExitCode> {
    let mut mask = false;
    let mut only_files = false;
    let mut files = Vec::new();
    let mut out = io::stdout().lock();

    for arg in std::env::args_os().skip(1) {
        match arg.to_str() {
            _ if only_files => files.push(arg),
            Some("--") => only_files = true,
            Some("--mask") => mask = true,
            Some("-h" | "--help") => {
                out.write_all(HELP.as_bytes())?;
                return Ok(ExitCode::SUCCESS);
            }
            Some("-V" | "--version") => {
                writeln!(out, "kapsid {}", env!("CARGO_PKG_VERSION"))?;
                return Ok(ExitCode::SUCCESS);
            }
            Some(s) if s.starts_with('-') && s != "-" => {
                return Err(io::Error::other(format!("unknown option: {s}")));
            }
            _ => files.push(arg),
        }
    }
    if files.is_empty() {
        files.push("-".into());
    }

    let mut found = false;
    let mut failed = false;
    for file in &files {
        let name = file.to_string_lossy();
        let read = if file == "-" {
            let mut text = String::new();
            io::stdin().read_to_string(&mut text).map(|_| text)
        } else {
            std::fs::read_to_string(file)
        };
        let text = match read {
            Ok(text) => text,
            Err(error) => {
                eprintln!("kapsid: {name}: {error}");
                failed = true;
                continue;
            }
        };
        if mask {
            out.write_all(kapsid::mask(&text).as_bytes())?;
        } else {
            found |= list(&mut out, &name, &text)?;
        }
    }
    out.flush()?;

    Ok(match (failed, found) {
        (true, _) => ExitCode::from(2),
        (false, true) => ExitCode::from(1),
        (false, false) => ExitCode::SUCCESS,
    })
}

/// Shows only the last two digits, never the number itself.
fn list(out: &mut impl Write, name: &str, text: &str) -> io::Result<bool> {
    let findings = kapsid::scan(text);
    let (mut line, mut column, mut last) = (1, 1, 0);
    for finding in &findings {
        for c in text[last..finding.range.start].chars() {
            if c == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }
        last = finding.range.start;
        let tail = &text[finding.range.end - 2..finding.range.end];
        writeln!(out, "{name}:{line}:{column}  {:5}  …{tail}", finding.kind)?;
    }
    Ok(!findings.is_empty())
}
