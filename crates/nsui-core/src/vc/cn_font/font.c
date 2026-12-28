// Freestanding ARM11 code. The VC's ResFont loader relocates CFNT in place.
// Only store the original, unrelocated bytes on SD.
typedef unsigned char u8;
typedef unsigned short u16;
typedef unsigned int u32;
#define WORD(p) (*(const u32 *)(p))
#define HALF(p) (*(const u16 *)(p))
#define CFNT 0x544e4643u
#define BLOCK 16384u
#define LIMIT 0x400000u
#define CACHE "/nsui-vc-zh-Hans-v1.bin"

extern u32 *commands(void);
extern int send(u32 handle);
extern void release(u32 handle);
extern u8 *memory(u32 op, u8 *addr, u32 zero, u32 size);

static int request(u32 h) { return send(h) >= 0 && (int)commands()[1] >= 0; }

static u32 open_file(u32 fs, int nand, u32 flags) {
    static const u32 title[] = {0x14102, 0x4009b, 0, 0};
    static const u32 romfs[5] = {0};
    u32 *c = commands();
    c[0] = 0x8030204; // FSUSER_OpenFileDirectly
    c[1] = 0;
    c[2] = nand ? 0x2345678a : 9;
    c[3] = nand ? 2 : 1;
    c[4] = nand ? sizeof title : 1;
    c[5] = nand ? 2 : 3;
    c[6] = nand ? sizeof romfs : sizeof CACHE;
    c[7] = flags;
    c[8] = 0;
    c[9] = (c[4] << 14) | 0x802;
    c[10] = (u32)(nand ? title : romfs);
    c[11] = (c[6] << 14) | 2;
    c[12] = nand ? (u32)romfs : (u32)CACHE;
    return request(fs) ? c[3] : 0;
}

static void close_file(u32 h) {
    commands()[0] = 0x8080000;
    send(h);
    release(h);
}

static int transfer(u32 h, u32 off, void *data, u32 n, int write) {
    u32 *c = commands();
    c[0] = write ? 0x8030102 : 0x80200c2;
    c[1] = off;
    c[2] = 0;
    c[3] = n;
    c[4] = 1; // flush writes
    c[4 + write] = (n << 4) | (write ? 10 : 12);
    c[5 + write] = (u32)data;
    return request(h) && c[2] == n;
}

// Level 3 RomFS. Follow the root's file list, not a fixed offset in the CFA.
static int locate(u32 h, u32 *start, u32 *length) {
    u32 hdr[10], file[24], at;
    const char *name = "cbf_zh-Hans-CN.bcfnt.lz";
    if (!transfer(h, 0, hdr, sizeof hdr, 0) || hdr[0] != 40 ||
        !transfer(h, hdr[3] + 12, &at, 4, 0)) return 0;
    for (int count = 0; count < 64 && at < hdr[8]; count++) {
        if (!transfer(h, hdr[7] + at, file, sizeof file, 0)) return 0;
        at = file[1];
        const u16 *s = (const u16 *)(file + 8);
        u32 i = 0;
        while (name[i] && s[i] == name[i]) i++;
        if (!name[i] && file[7] == 2*i && !file[3] && !file[5] && file[4] <= 2*LIMIT) {
            *start = hdr[9] + file[2];
            *length = file[4];
            return 1;
        }
    }
    return 0;
}

typedef struct { u32 h, off, left, pos, end; u8 *buf; } Input;
static int next(Input *in) {
    if (in->pos == in->end) {
        u32 n = in->left < BLOCK ? in->left : BLOCK;
        if (!n || !transfer(in->h, in->off, in->buf, n, 0)) return -1;
        in->left -= n;
        in->off += n;
        in->pos = 0;
        in->end = n;
    }
    return in->buf[in->pos++];
}

static int unpack(Input *in, u8 *dst, u32 size) {
    u32 pos = 0;
    while (pos < size) {
        int flags = next(in);
        if (flags < 0) return 0;
        for (int mask = 128; mask && pos < size; mask >>= 1) {
            int a = next(in);
            if (a < 0) return 0;
            if (!(flags & mask)) { dst[pos++] = a; continue; }
            u32 len = (a >> 4) + 1;
            if (len <= 2) {
                int b = next(in);
                if (b < 0) return 0;
                u32 v = ((a & 15) << 8) | b;
                if (len == 2) {
                    int c = next(in);
                    if (c < 0) return 0;
                    v = (v << 8) | c;
                }
                len = (v >> 4) + (len == 1 ? 17 : 273);
                a = v;
            }
            int lo = next(in);
            u32 back = ((a & 15) << 8) + lo + 1;
            if (lo < 0 || back > pos || len > size - pos) return 0;
            while (len--) { dst[pos] = dst[pos - back]; pos++; }
        }
    }
    return 1;
}

static u32 checksum(const u8 *p, u32 n) {
    u32 v = 2166136261u;
    while (n--) v = (v ^ *p++) * 16777619u;
    return v;
}

static int valid(const u8 *p, u32 size) {
    if (WORD(p) != CFNT || WORD(p+4) != 0x14feff || WORD(p+8) != 0x3000000 ||
        WORD(p+12) != size || WORD(p+20) != 0x464e4946) return 0;
    // Follow the same block chain as ResFont. Each link points eight bytes
    // past its block header. Only accept the stock FINF/TGLP/CWDH/CMAP layout.
    u32 at = 20, blocks = HALF(p+16), width = 0, map = 0, glyphs = 0;
    for (u32 i = 0; i < blocks; i++) {
        if (at > size-8 || (at & 3)) return 0;
        u32 n = WORD(p+at+4);
        if (n < 8 || n > size-at) return 0;
        const u8 *b = p + at;
        if (i == 0) {
            if (n < 32 || WORD(b+16) != at+n+8) return 0;
            width = WORD(b+20);
            map = WORD(b+24);
        } else if (i == 1) {
            if (WORD(b) != 0x504c4754 || n < 32) return 0;
            u32 sheet = WORD(b+12), sheets = HALF(b+16), off = WORD(b+28);
            u32 cols = HALF(b+20), rows = HALF(b+22);
            if (off < at+32 || off > at+n || !sheet || !sheets || sheets > 256 ||
                !cols || !rows || cols > 256 || rows > 256 || sheet > LIMIT ||
                sheets*sheet > at+n-off) return 0;
            glyphs = cols*rows*sheets;
        } else {
            if (n < 16 || HALF(b+10) < HALF(b+8)) return 0;
            u32 count = HALF(b+10) - HALF(b+8) + 1;
            if (width) {
                if (WORD(b) != 0x48445743 || width != at+8 ||
                    HALF(b+10) >= glyphs || 16+3*count > n) return 0;
                width = WORD(b+12);
            } else {
                if (WORD(b) != 0x50414d43 || map != at+8 || n < 22) return 0;
                u32 method = HALF(b+12), first = HALF(b+20);
                if (method > 2 || (method == 0 && first+count > glyphs) ||
                    (method == 1 && 20+2*count > n) || (method == 2 && 22+4*first > n)) return 0;
                map = WORD(b+16);
            }
        }
        at += n;
    }
    return at == size && blocks >= 4 && !width && !map;
}

static void store(u32 fs, u8 *font, u32 n) {
    u32 h = open_file(fs, 0, 6);
    if (!h) return;
    // Commit the checksum last. Short/interrupted writes never count as hits.
    u32 header[] = {0x3143534e, n, checksum(font, n)};
    if (transfer(h, sizeof header, font, n, 1)) transfer(h, 0, header, sizeof header, 1);
    close_file(h);
}

static u8 *load(u32 fs, int nand) {
    u32 h = open_file(fs, nand, 1);
    if (!h) return 0;
    u32 start = 0, length = 0, head[4], n, skip = 0;
    u8 *font = 0;
    if (nand && !locate(h, &start, &length)) goto done;
    if (!transfer(h, start, head, sizeof head, 0)) goto done;
    if (!nand) {
        if (head[0] != 0x3143534e) goto done;
        n = head[1];
        start = 12;
    } else if (head[0] == CFNT) {
        n = length;
    } else {
        if ((head[0] & 255) != 17) goto done;
        n = head[0] >> 8;
        skip = n ? 4 : 8;
        if (!n) n = head[1];
        if (length <= skip) goto done;
    }
    if (n < 128 || n > LIMIT) goto done;
    u32 pages = (n + 4095) & ~4095u;
    u32 bytes = pages + (skip ? BLOCK : 0);
    font = memory(0x10003, 0, 0, bytes); // MEMOP_ALLOC_LINEAR, GPU readable
    if (!font) goto done;
    Input in = {h, start+skip, length-skip, 0, 0, font+pages};
    int ok = skip ? unpack(&in, font, n) : transfer(h, start, font, n, 0);
    if (!ok || !valid(font, n) || (!nand && checksum(font, n) != head[2])) {
        memory(1, font, 0, bytes);
        font = 0;
    } else if (nand) store(fs, font, n);
done:
    close_file(h);
    return font;
}

u8 *font_get(u8 *shared, u32 *fs, u8 **state) {
    if (!*state && *fs) {
        u8 *font = load(*fs, 0);
        if (!font) font = load(*fs, 1);
        *state = font ? font : (u8 *)1;
    }
    if ((u32)*state > 1) return *state;
    return shared ? shared + 128 : 0;
}
