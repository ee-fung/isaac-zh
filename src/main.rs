use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const LANGUAGE_ID: u8 = 13;

/// Original function bytes around the language-default assignments.
/// `?` matches any byte; `*` positions are the language ID defaults (0 or 13).
const LANGUAGE_SIGNATURE: &[u8] = &[
    0x55, 0x8b, 0xec, 0x83, 0xec, 0x10, 0x56, 0x57, 0x8b, 0xf1, 0xc7, 0x45, 0xfc, b'*', 0x00,
    0x00, 0x00, 0x8d, 0x45, 0xfc, 0x50, 0x8d, 0x45, 0xf0, 0x50, 0x8d, 0x8e, 0x24, 0xa9, 0x04,
    0x00, 0xe8, b'?', b'?', b'?', b'?', 0x8b, 0x45, 0xf8, 0x80, 0x78, 0x0d, 0x00, 0x75, 0x18,
    0x83, 0x78, 0x10, b'*', 0x7f, 0x12, 0x3b, 0x86, 0x24, 0xa9, 0x04, 0x00, 0x74, 0x0a, 0xc7,
    0x86, 0x20, 0xa9, 0x04, 0x00, b'*', 0x00, 0x00, 0x00, 0x8d, 0x45, 0xfc, 0xc7, 0x45, 0xfc,
    b'*', 0x00, 0x00, 0x00, 0x50, 0x8d, 0x45, 0xf0, 0x50, 0x8d, 0x8e, 0x3c, 0xa9, 0x04, 0x00,
    0xe8, b'?', b'?', b'?', b'?', 0x8b, 0x45, 0xf8, 0x80, 0x78, 0x0d, 0x00, 0x75, 0x18, 0x83,
    0x78, 0x10, b'*', 0x7f, 0x12, 0x3b, 0x86, 0x3c, 0xa9, 0x04, 0x00, 0x74, 0x0a, 0xc7, 0x86,
    0x38, 0xa9, 0x04, 0x00, b'*', 0x00, 0x00, 0x00, 0xe8, b'?', b'?', b'?', b'?', 0x5f, 0x5e,
    0x8b, 0xe5, 0x5d, 0xc2, 0x04, 0x00,
];

const ZH_ARCHIVE_SOURCE: &str = "res/repentance_zh.a.copy";
const ZH_ARCHIVE_TARGET: &str = "resources/packed/repentance_zh.a";

fn signature_matches(window: &[u8]) -> bool {
    LANGUAGE_SIGNATURE.iter().enumerate().all(|(i, &expected)| match expected {
        b'?' => true,
        b'*' => window[i] == 0 || window[i] == LANGUAGE_ID,
        _ => window[i] == expected,
    })
}

fn find_slot_offsets(data: &[u8]) -> Result<Vec<usize>, String> {
    let mut matches = Vec::new();
    let width = LANGUAGE_SIGNATURE.len();
    if data.len() < width {
        return Err("unsupported isaac-ng.exe: language signature not found".into());
    }
    for start in 0..=data.len() - width {
        if signature_matches(&data[start..start + width]) {
            let slots = LANGUAGE_SIGNATURE
                .iter()
                .enumerate()
                .filter_map(|(i, &b)| (b == b'*').then_some(start + i))
                .collect::<Vec<_>>();
            matches.push(slots);
        }
    }
    match matches.len() {
        0 => Err("unsupported isaac-ng.exe: language signature not found".into()),
        1 => Ok(matches.remove(0)),
        n => Err(format!("unsupported isaac-ng.exe: language signature matched {n} times")),
    }
}

fn patch_exe_bytes(data: &mut [u8]) -> Result<bool, String> {
    let slots = find_slot_offsets(data)?;
    let mut changed = false;
    for offset in slots {
        if data[offset] == 0 {
            data[offset] = LANGUAGE_ID;
            changed = true;
        } else if data[offset] != LANGUAGE_ID {
            return Err(format!("unexpected language byte {} at offset {offset:#x}", data[offset]));
        }
    }
    Ok(changed)
}

fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing parent"))?;
    fs::create_dir_all(parent)?;
    let tmp = parent.join(format!(".{}.{}.tmp", path.file_name().unwrap().to_string_lossy(), std::process::id()));
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}

fn patch_game(game_dir: &Path, zh_dir: &Path) -> Result<(), String> {
    let exe = game_dir.join("isaac-ng.exe");
    let mut data = fs::read(&exe).map_err(|e| format!("read {}: {e}", exe.display()))?;
    let changed = patch_exe_bytes(&mut data)?;
    let source = zh_dir.join(ZH_ARCHIVE_SOURCE);
    let archive = fs::read(&source).map_err(|e| format!("read {}: {e}", source.display()))?;
    if changed {
        atomic_write(&exe, &data).map_err(|e| format!("write {}: {e}", exe.display()))?;
        println!("patched {}", exe.display());
    } else {
        println!("already patched {}", exe.display());
    }
    let target = game_dir.join(ZH_ARCHIVE_TARGET);
    atomic_write(&target, &archive).map_err(|e| format!("write {}: {e}", target.display()))?;
    println!("copied {}", target.display());
    Ok(())
}

fn usage(program: &str) -> String {
    format!("usage: {program} <game-dir> [zh-dir]\n\ndefault zh-dir: ./zh")
}

fn main() -> ExitCode {
    let mut args = env::args();
    let program = args.next().unwrap_or_else(|| "isaac-zh".into());
    let Some(game_dir) = args.next() else {
        eprintln!("{}", usage(&program));
        return ExitCode::from(2);
    };
    if game_dir == "-h" || game_dir == "--help" {
        println!("{}", usage(&program));
        return ExitCode::SUCCESS;
    }
    let zh_dir = args.next().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("zh"));
    if args.next().is_some() {
        eprintln!("{}", usage(&program));
        return ExitCode::from(2);
    }
    match patch_game(Path::new(&game_dir), &zh_dir) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<u8> {
        let mut data = vec![0u8; 16 + LANGUAGE_SIGNATURE.len() + 16];
        for (i, &b) in LANGUAGE_SIGNATURE.iter().enumerate() {
            data[16 + i] = if b == b'*' || b == b'?' { 0 } else { b };
        }
        data
    }

    #[test]
    fn patches_only_language_slots() {
        let mut data = fixture();
        assert!(patch_exe_bytes(&mut data).unwrap());
        let slots: Vec<_> = (0..data.len()).filter(|&i| data[i] == LANGUAGE_ID).collect();
        assert_eq!(slots.len(), 8);
        assert_eq!(data[0], 0);
    }

    #[test]
    fn patch_is_idempotent() {
        let mut data = fixture();
        assert!(patch_exe_bytes(&mut data).unwrap());
        assert!(!patch_exe_bytes(&mut data).unwrap());
    }

    #[test]
    fn rejects_unknown_binary() {
        let mut data = vec![0u8; 64];
        assert!(patch_exe_bytes(&mut data).is_err());
    }
}
