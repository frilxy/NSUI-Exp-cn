//! Install a private font getter in the known VC builds. No font bytes are shipped.
use crate::{base::BaseCia, Error, Result};
use nsui_formats::{lz::blz_decompress, sha256_hex};

const LOADER: &[u8] = include_bytes!("font.bin");
const BASE: usize = 0x100000;
const TABLE: usize = 4112;
const STATE: usize = 2048; // ARM32 State in font.c
const CACHE: &str = "/3ds/3dfc/cache/zh-Hans.3dfc";
const LOG: &str = "/3ds/3dfc/logs/nsui-vc.log";

// Move constants into already reserved data-page padding. The freestanding
// loader has only 4112 executable bytes; no pointers are persisted to SD.
fn init_state(state: &mut [u8]) {
    let (crc, rest) = state[32..].split_at_mut(1024);
    for i in 0..256u32 {
        let mut v = i;
        for _ in 0..8 {
            v = (v >> 1) ^ if v & 1 == 0 { 0 } else { 0xedb88320 };
        }
        put(crc, i as usize * 4, v as usize);
    }
    let (paths, rest) = rest.split_at_mut(8 * 40);
    for (slot, path) in paths.chunks_exact_mut(40).zip([
        "/3ds",
        "/3ds/3dfc",
        "/3ds/3dfc/cache",
        "/3ds/3dfc/logs",
        CACHE,
        &format!("{CACHE}.tmp"),
        &format!("{CACHE}.bak"),
        LOG,
    ]) {
        assert!(path.len() < slot.len());
        slot[..path.len()].copy_from_slice(path.as_bytes());
    }
    let (text, labels) = rest.split_at_mut(12 * 32);
    for (slot, line) in text.chunks_exact_mut(32).zip([
        "[3DFC]\napp=nsui-vc\nformat=1",
        "title_id=0004009B00014102",
        "last_rc=",
        "cache=",
        "title=",
        "alloc=",
        "bytes=",
        "bad_block=",
        "U+8FDB=",
        "U+5355=",
        "save=",
        "source=",
    ]) {
        slot.fill(b' ');
        slot[31] = b'\n';
        let start = if line.ends_with('=') {
            16 - line.len()
        } else {
            0
        };
        slot[start..start + line.len()].copy_from_slice(line.as_bytes());
        if start != 0 {
            slot[16..20].copy_from_slice(b"skip");
        }
    }
    for (slot, label) in labels.chunks_exact_mut(16).zip([
        "romfs",
        "read_header",
        "unsupported",
        "format",
        "wrong_title",
        "file_size",
        "lz_header",
        "size",
        "linear_alloc",
        "lz11",
        "read_data",
        "bad_crc",
        "invalid_cfnt",
        "ok",
        "failed",
        "system",
        "cache",
        "title",
    ]) {
        slot.fill(b' ');
        slot[..label.len()].copy_from_slice(label.as_bytes());
    }
}

// The SDK normally assigns all remaining commit to its heaps. Azahar may
// report an over-limit reservation but still let the later linear alloc pass.
// Budget 0x410000 (4 MiB font + 32 KiB input, rounded up) before subtracting
// current commit. Never change the OS limit or the fixed SDK heap addresses.
fn heap_budget(getter: usize) -> (usize, usize) {
    match getter {
        0x899e4 => (0x8f710, 5), // SNES uses r5, before its 96 MiB cap
        0x8edbc => (0x95030, 5),
        0x88ce0 => (0x8eee4, 5),
        _ => (0, 4), // GB / NES: fourth startup BL, plus 12 bytes
    }
}

fn word(b: &[u8], at: usize) -> usize {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize
}
fn put(b: &mut [u8], at: usize, n: usize) {
    b[at..at + 4].copy_from_slice(&(n as u32).to_le_bytes());
}

pub(crate) fn install(base: &mut BaseCia) -> Result<()> {
    let unsupported = || Error::Invalid("VC 中文字体加载器不支持此模板版本".into());
    let mut x = base.exheader.clone();
    if x.len() < 0x800 || x[13] & 1 == 0 || word(&x, 16) != BASE {
        return Err(unsupported());
    }
    let mut code = blz_decompress(base.exefs_section(".code").ok_or_else(unsupported)?)?;
    // SHA-256 prefixes of the uncompressed builds. NES also has BCLIM variants.
    // Offsets of GetSharedFont and the SDK sin/cos table, fs:USER global VA.
    let (getter, table, fs) = match &sha256_hex(&code)[..16] {
        "1918080c763775f3" => (0xfddc, 0xab888, 0x1bf498), // GB
        "0d2910a5e1d2c2d9" => (0xf6a4, 0xe3160, 0x268330), // alternative
        "397d3acc28fed42c" => (0x80068, 0x1055ec, 0x21d110), // linking
        "6c5d49f62016def5" => (0x842e8, 0x10cc9c, 0x231fb0), // GBC
        "2f5d37205894702f" | "9d06342e0f304788" => (0x10514, 0xeb13c, 0x271530),
        "119c5614de5f3b44" | "a77be525c16465a6" => (0x104f0, 0xeb190, 0x271558),
        "1b47e40a75fdfe8d" | "dd68e4127ccb971a" => (0x104fc, 0xeb190, 0x271538),
        "b65f1bbf0d5b5a8c" => (0x899e4, 0xff17c, 0x22f190), // SNES
        "5595be9c52e60541" => (0x8edbc, 0x10917c, 0x238190), // CX4
        "a77dae55bfa3a5cb" => (0x88ce0, 0xff17c, 0x22e190), // S-DD1
        _ => return Err(unsupported()),
    };
    let ro = word(&x, 32);
    let (mut budget, reg) = heap_budget(getter);
    if budget == 0 {
        let call = word(&code, 12);
        if call >> 24 != 0xeb {
            return Err(unsupported());
        }
        budget = 32 + (call & 0xffffff) * 4;
    }
    if budget + 12 > code.len()
        || word(&code, budget) != (0xe1a00000 | reg << 12)
        || word(&code, budget + 4) >> 24 != 0xeb
        || word(&code, budget + 8) != (0xe0400000 | reg << 16)
    {
        return Err(unsupported());
    }
    if matches!(getter, 0x80068 | 0x842e8) {
        // Linking/GBC need their original normal heap for fixed startup
        // allocations. Trim the linear pool instead, after its size is chosen.
        let linear = budget + 56;
        if word(&code, linear) != 0xe1a00004 || word(&code, linear + 8) >> 24 != 0xeb {
            return Err(unsupported());
        }
        put(&mut code, linear, 0xe2440841); // sub r0,r4,#0x410000
    } else {
        // mov rN,r0 -> sub rN,r0,#0x410000 (0x41 ROR 16)
        put(&mut code, budget, 0xe2400841 | reg << 12);
    }
    let data = word(&x, 48);
    let end = data as u64 + word(&x, 56) as u64 + word(&x, 60) as u64;
    if ro != BASE + word(&x, 20) * 4096
        || data != ro + word(&x, 36) * 4096
        || data + word(&x, 52) * 4096 != BASE + code.len()
        || end > 0x1000000
        || !(ro..data).contains(&(BASE + table))
        || fs < data
        || fs >= end as usize
        || LOADER.len() > TABLE
        || word(&code, getter + 16) != 0xe12fff1e
    {
        return Err(unsupported());
    }
    // Keep every original VA, including the zero-filled BSS. Move only the
    // lookup table to the end of writable data and retarget its literal loads.
    let relocated = (end as usize).next_multiple_of(4096);
    let state = relocated + TABLE;
    let mut refs = 0;
    for off in (0..ro - BASE).step_by(4) {
        if word(&code, off) == BASE + table {
            put(&mut code, off, relocated);
            refs += 1;
        }
    }
    if refs != if getter == 0xf6a4 { 2 } else { 3 } || relocated < BASE + code.len() {
        return Err(unsupported());
    }
    code.resize(relocated - BASE, 0);
    code.extend_from_within(table..table + TABLE);
    code.resize((state + STATE - BASE).next_multiple_of(4096), 0);
    init_state(&mut code[state - BASE..state - BASE + STATE]);
    code[table..table + LOADER.len()].copy_from_slice(LOADER);
    put(&mut code, table + 12, fs);
    put(&mut code, table + 16, state);
    // Preserve the two original loads of the shared block into r0.
    put(&mut code, getter + 8, 0xe51ff004); // ldr pc, [pc, #-4]
    put(&mut code, getter + 12, BASE + table);

    // Extend RX through the loader, leaving the remaining read-only pages R.
    let split = (BASE + table + LOADER.len()).next_multiple_of(4096);
    let ro_end = ro + word(&x, 40);
    if split >= ro_end || ro_end > data {
        return Err(unsupported());
    }
    put(&mut x, 20, (split - BASE) / 4096);
    put(&mut x, 24, split - BASE);
    put(&mut x, 32, split);
    put(&mut x, 36, (data - split) / 4096);
    put(&mut x, 40, ro_end - split);
    put(&mut x, 52, (BASE + code.len() - data) / 4096);
    put(&mut x, 56, state + STATE - data);
    put(&mut x, 60, 0);
    x[13] &= !1; // uncompressed ExeFS
    for offset in [0x248, 0x648] {
        x[offset] |= 0x81; // title content access and SDMC read/write
    }
    base.set_exefs(".code", code)?;
    base.exheader = x;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_matches_3dfc_v1() {
        let mut data = [0; STATE];
        init_state(&mut data);
        let crc = b"123456789".iter().fold(u32::MAX, |v, &ch| {
            (v >> 8) ^ word(&data, 32 + usize::from(v as u8 ^ ch) * 4) as u32
        });
        assert_eq!(!crc, 0xcbf43926);
        let paths = &data[1056..1376];
        for (index, expected) in [
            (4, CACHE),
            (5, &format!("{CACHE}.tmp")),
            (6, &format!("{CACHE}.bak")),
            (7, LOG),
        ] {
            let slot = &paths[index * 40..][..40];
            assert_eq!(slot.split(|&v| v == 0).next().unwrap(), expected.as_bytes());
        }
        assert!(data[1376..1760]
            .chunks_exact(32)
            .all(|row| row[31] == b'\n'));
    }

    #[test]
    fn bundled_templates_round_trip() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recursos");
        for name in [
            "gb_vc",
            "gb_vc_alternative",
            "gb_vc_linking",
            "gbc_vc_new",
            "nes_vc",
            "nes_vc_dlp_child",
            "nes_vc_dlp_parent",
            "snes_vc",
            "snes_vc_cx4",
            "snes_vc_sdd1",
        ] {
            let mut b =
                BaseCia::open(&std::fs::read(root.join(format!("base_cia_{name}"))).unwrap())
                    .unwrap();
            let old = b.exheader.clone();
            super::super::menu_zh::apply(&mut b);
            install(&mut b).unwrap_or_else(|e| panic!("{name}: {e}"));
            let bytes = b.build(0, 0).unwrap();
            let result = BaseCia::open(&bytes).unwrap();
            let x = &result.exheader;
            let code = result.exefs_section(".code").unwrap();
            assert_eq!(word(x, 48), word(&old, 48));
            assert_eq!(word(x, 48) + word(x, 52) * 4096, BASE + code.len());
            assert_eq!(x[13] & 1, 0);
            assert_eq!(x[0x248] & 0x81, 0x81);
            let reserve = if matches!(name, "gb_vc_linking" | "gbc_vc_new") {
                0xe2440841
            } else if name.starts_with("snes") {
                0xe2405841u32
            } else {
                0xe2404841
            };
            assert!(code.chunks_exact(4).any(|w| w == reserve.to_le_bytes()));
            for path in [CACHE, LOG] {
                assert!(code.windows(path.len()).any(|w| w == path.as_bytes()));
            }
            assert!(code.windows(LOADER.len() - 20).any(|s| s == &LOADER[20..]));
            assert!(install(&mut b).is_err());
            if let Some(dir) = std::env::var_os("VC_TEST_OUT") {
                std::fs::write(
                    std::path::Path::new(&dir).join(format!("{name}.cia")),
                    bytes,
                )
                .unwrap();
            }
        }
    }
}
