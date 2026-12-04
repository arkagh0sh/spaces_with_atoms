//! Applies the repairs of a referee report to a LaTeX file, mechanically.
//!
//! The report lists each repair as two fenced blocks:
//!
//!     **Old.**            or   **Old (note).**
//!     ```latex                 ```latex
//!     ...                      ...
//!     ```                      ```
//!     **New.**            or   **New (note).**
//!     ```latex                 ```latex
//!     ...                      ...
//!     ```                      ```
//!
//! Pairs marked "(note)" apply to the full note; the other pairs apply to
//! the chapter file. Each old text must occur exactly once in the current
//! text (the repairs are applied in order). The program prints one line per
//! repair and writes the repaired files.
//!
//! Usage: judge_apply_repairs REPORT CHAPTER CHAPTER_OUT [NOTE NOTE_OUT]

use std::fs;

#[derive(Clone, Copy, PartialEq)]
enum Target {
    Chapter,
    Note,
}

struct Block {
    kind_old : bool,
    target : Target,
    text : String,
    line : usize,
}

fn parse_blocks(report : &str) -> Vec<Block> {
    let lines : Vec<&str> = report.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim();
        let header = match t {
            "**Old.**" => Some((true, Target::Chapter)),
            "**New.**" => Some((false, Target::Chapter)),
            "**Old (note).**" => Some((true, Target::Note)),
            "**New (note).**" => Some((false, Target::Note)),
            _ => None,
        };
        if let Some((kind_old, target)) = header {
            let start_line = i + 1;
            i += 1;
            while i < lines.len() && lines[i].trim().is_empty() {
                i += 1;
            }
            assert!(
                i < lines.len() && lines[i].trim() == "```latex",
                "line {}: a header must be followed by a ```latex block",
                start_line
            );
            i += 1;
            let mut body : Vec<&str> = Vec::new();
            while i < lines.len() && lines[i].trim_end() != "```" {
                body.push(lines[i]);
                i += 1;
            }
            assert!(i < lines.len(), "line {}: unterminated block", start_line);
            blocks.push(Block { kind_old, target, text : body.join("\n"), line : start_line });
        }
        i += 1;
    }
    blocks
}

fn count(haystack : &str, needle : &str) -> usize {
    if needle.is_empty() {
        return 0;
    }
    haystack.matches(needle).count()
}

fn main() {
    let args : Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 3 && args.len() != 5 {
        eprintln!("usage: judge_apply_repairs REPORT CHAPTER CHAPTER_OUT [NOTE NOTE_OUT]");
        std::process::exit(2);
    }
    let report = fs::read_to_string(&args[0]).expect("read report");
    let mut chapter = fs::read_to_string(&args[1]).expect("read chapter");
    let mut note = if args.len() == 5 {
        Some(fs::read_to_string(&args[3]).expect("read note"))
    } else {
        None
    };
    let blocks = parse_blocks(&report);
    assert!(blocks.len() % 2 == 0, "odd number of blocks");
    let mut failures = 0;
    let mut applied = 0;
    for pair in blocks.chunks(2) {
        let (old, new) = (&pair[0], &pair[1]);
        assert!(old.kind_old && !new.kind_old, "line {}: expected Old then New", old.line);
        assert!(old.target == new.target, "line {}: targets differ", old.line);
        let text = match old.target {
            Target::Chapter => &mut chapter,
            Target::Note => match note.as_mut() {
                Some(n) => n,
                None => {
                    println!("report line {:4}: note repair skipped (no note given)", old.line);
                    continue;
                }
            },
        };
        let c = count(text, &old.text);
        if c == 1 {
            *text = text.replacen(&old.text, &new.text, 1);
            applied += 1;
            println!("report line {:4}: applied", old.line);
        } else {
            failures += 1;
            println!("report line {:4}: old text occurs {} times, NOT applied", old.line, c);
        }
    }
    fs::write(&args[2], &chapter).expect("write chapter");
    if let (Some(n), Some(path)) = (note.as_ref(), args.get(4)) {
        fs::write(path, n).expect("write note");
    }
    println!("repairs applied: {applied}, failures: {failures}");
    if failures > 0 {
        std::process::exit(1);
    }
}
