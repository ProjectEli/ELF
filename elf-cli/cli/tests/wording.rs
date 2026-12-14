//! 표현 검사(v3.11 S067 t01) — 영어 관용구의 직역(on the spot, in place)이 ELF 문서와 CLI 소스에 다시 들어오지 않게 함.
//! 대상 = 관리 템플릿 md, 공개 한국어 문서(`docs/*.ko.md`, `README.ko.md`, `elf-cli/CLI.ko.md`), CLI 소스(`src/legacy/`
//! 동결 사본 제외). 허용 = 규칙 줄(LLMcliche §6, AGENTS 소통 요약)만. 뜻을 가려 검사할 수 없어 문자열 일치로 봄.

use std::fs;
use std::path::{Path, PathBuf};

const PHRASES: [&str; 2] = ["그 자리에서", "제자리"];
/// 규칙 줄 표지(이 문자열이 든 줄은 표현을 예로 듦)
const RULE_MARKERS: [&str; 2] = ["뜻은 풀어 씀", "뜻을 풀어 씀"];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn walk(dir: &Path, ext: &str, skip: &[&str], out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if !skip.iter().any(|s| p.ends_with(s)) {
                walk(&p, ext, skip, out);
            }
        } else if p.extension().is_some_and(|x| x == ext) {
            out.push(p);
        }
    }
}

#[test]
fn no_word_for_word_idioms_in_docs_and_sources() {
    let r = repo();
    let mut files = Vec::new();
    walk(&r.join("elf-cli/templates"), "md", &[], &mut files);
    walk(&r.join("elf-cli/cli/src"), "rs", &["legacy"], &mut files);
    for f in ["README.ko.md", "elf-cli/CLI.ko.md"] {
        files.push(r.join(f));
    }
    if let Ok(rd) = fs::read_dir(r.join("docs")) {
        files.extend(rd.flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".ko.md")));
    }
    assert!(files.len() > 40, "scanned {} files", files.len());
    let mut found = Vec::new();
    let mut rule_lines = 0;
    for f in &files {
        let Ok(text) = fs::read_to_string(f) else { continue };
        for (i, l) in text.lines().enumerate() {
            if !PHRASES.iter().any(|p| l.contains(p)) {
                continue;
            }
            if RULE_MARKERS.iter().any(|m| l.contains(m)) {
                rule_lines += 1;
                continue;
            }
            found.push(format!("{}:{}", f.strip_prefix(&r).unwrap_or(f).display(), i + 1));
        }
    }
    assert!(found.is_empty(), "word-for-word idioms (write the meaning instead, LLMcliche §6): {found:?}");
    assert_eq!(rule_lines, 2, "the rule lines in LLMcliche.md §6 and AGENTS.md");
}
