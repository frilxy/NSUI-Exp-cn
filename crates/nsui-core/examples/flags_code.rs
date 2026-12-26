fn main() {
    for f in std::env::args().skip(1) {
        let b = nsui_core::base::BaseCia::open(&std::fs::read(&f).unwrap()).unwrap();
        println!("{f}: flag 0x0D = {:#04x}, .code {} bytes", b.exheader[0x0D], b.exefs_section(".code").map_or(0, |c| c.len()));
    }
}
