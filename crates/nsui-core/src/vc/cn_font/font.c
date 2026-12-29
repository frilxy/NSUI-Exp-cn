// Freestanding VC loader: read only the NAND font title, once per process.
// ResFont relocates the validated CFNT in place. No persistent font files.
typedef unsigned char u8;
typedef unsigned short u16;
typedef unsigned int u32;
#define WORD(p) (*(const u32 *)(p))
#define HALF(p) (*(const u16 *)(p))
#define CFNT 0x544e4643u
#define LIMIT 0x400000u
#define BUDGET 0x410000u // unchanged heap reservation in mod.rs
#define MIN_BLOCK (32u << 10)
#define MAX_BLOCK (256u << 10)
#define LO 0x14102u
#define HI 0x4009bu
#define ALLOC_LINEAR 0x10003u
#define FREE 1u

extern u32 *commands(void);
extern int send(u32 handle);
extern void release(u32 handle);
extern u8 *memory(u32 op, u8 *addr, u32 zero, u32 size);

static int request(u32 h) {
    return send(h) >= 0 && (int)commands()[1] >= 0;
}

static u32 open_title(u32 fs) {
    static const u32 title[] = {LO, HI, 0, 0}, romfs[5] = {0};
    u32 *c = commands();
    c[0] = 0x8030204; // FSUSER_OpenFileDirectly
    c[1] = 0; c[2] = 0x2345678a;
    c[3] = 2; c[4] = sizeof title;
    c[5] = 2; c[6] = sizeof romfs;
    c[7] = 1; c[8] = 0;
    c[9] = (sizeof title << 14) | 0x802; c[10] = (u32)title;
    c[11] = (sizeof romfs << 14) | 2; c[12] = (u32)romfs;
    return request(fs) ? c[3] : 0;
}

static void close_file(u32 h) {
    commands()[0] = 0x8080000;
    send(h);
    release(h);
}

static int read_at(u32 h, u32 off, void *data, u32 n) {
    u32 *c = commands();
    c[0] = 0x80200c2; // FSFILE_Read
    c[1] = off;
    c[2] = 0;
    c[3] = n;
    c[4] = (n << 4) | 12;
    c[5] = (u32)data;
    return request(h) && c[2] == n;
}

// Level 3 RomFS. Follow the root's file list, not a fixed offset in the CFA.
static int locate(u32 h, u32 *start, u32 *length) {
    u32 hdr[10], file[24], at;
    const char *name = "cbf_zh-Hans-CN.bcfnt.lz";
    if (!read_at(h, 0, hdr, sizeof hdr) || hdr[0] != 40 ||
        !read_at(h, hdr[3] + 12, &at, 4)) return 0;
    for (int count = 0; count < 64 && at < hdr[8]; count++) {
        if (!read_at(h, hdr[7] + at, file, sizeof file)) return 0;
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

typedef struct { u32 h, off, left, pos, end; u8 *buf; u32 capacity; } Input;
static int next(Input *in) {
    if (in->pos == in->end) {
        u32 n = in->left < in->capacity ? in->left : in->capacity;
        if (!n || !read_at(in->h, in->off, in->buf, n)) return -1;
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

static int valid(const u8 *p, u32 size) {
    if (WORD(p) != CFNT || WORD(p+4) != 0x14feff || WORD(p+8) != 0x3000000 ||
        WORD(p+12) != size || WORD(p+20) != 0x464e4946) return 0;
    // Follow the same block chain as ResFont. Each link points eight bytes
    // past its block header. Only accept the stock FINF/TGLP/CWDH/CMAP layout.
    u32 at = 20, blocks = WORD(p+16), width = 0, map = 0, glyphs = 0;
    for (u32 i = 0; i < blocks; i++) {
        if (at > size-8 || (at & 3)) return 0;
        u32 n = WORD(p+at+4);
        if (n < 8 || n > size-at) return 0;
        const u8 *b = p + at;
        if (i == 0) {
            if (n < 32 || WORD(b+16) != at+n+8) return 0;
            width = WORD(b+20);
            map = WORD(b+24);
            if (!width || !map) return 0;
        } else if (i == 1) {
            if (WORD(b) != 0x504c4754 || n < 32) return 0;
            u32 sheet = WORD(b+12), sheets = HALF(b+16), off = WORD(b+28);
            u32 cols = HALF(b+20), rows = HALF(b+22);
            if (off < at+32 || off > at+n || !sheet || !sheets || sheets > 256 ||
                !cols || !rows || cols > 256 || rows > 256 || sheet > LIMIT ||
                sheets*sheet > at+n-off) return 0;
            glyphs = cols*rows*sheets;
            u32 alt = HALF(p+30);
            if (!b[8] || !b[9] || !HALF(b+24) || !HALF(b+26) ||
                (alt != 0xffff && alt >= glyphs)) return 0;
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
                if (method) {
                    u32 entries = method == 1 ? count : first;
                    for (u32 j=0; j<entries; j++) {
                        u32 idx = HALF(b+(method == 1 ? 20+2*j : 24+4*j));
                        if (idx != 0xffff && idx >= glyphs) return 0;
                    }
                }
                map = WORD(b+16);
            }
        }
        at += n;
    }
    return at == size && blocks >= 4 && !width && !map;
}

// Never free a subrange of the live font allocation. Each retry is for a
// separate, page-aligned block, released immediately after the last read.
static int unpack_file(u32 h, u32 start, u32 length, u8 *font, u32 size, u32 pages) {
    for (u32 cap = MAX_BLOCK; cap >= MIN_BLOCK; cap >>= 1) {
        if (cap > BUDGET - pages) continue;
        u8 *buf = memory(ALLOC_LINEAR, 0, 0, cap);
        if (!buf) continue;
        Input in = {h, start, length, 0, 0, buf, cap};
        int ok = unpack(&in, font, size);
        memory(FREE, buf, 0, cap);
        return ok;
    }
    return 0;
}

static u8 *load(u32 h) {
    u32 start, length, head[2];
    if (!locate(h, &start, &length) || length < sizeof head ||
        start > ~0u - length || !read_at(h, start, head, sizeof head)) return 0;
    u32 n = length, skip = 0;
    if (head[0] != CFNT) {
        if ((head[0] & 255) != 17) return 0;
        n = head[0] >> 8;
        skip = n ? 4 : 8;
        if (!n) n = head[1];
        if (length <= skip) return 0;
    }
    if (n < 128 || n > LIMIT) return 0;
    u32 pages = (n + 4095) & ~4095u;
    u8 *font = memory(ALLOC_LINEAR, 0, 0, pages);
    if (!font) return 0;
    int ok = skip ? unpack_file(h, start+skip, length-skip, font, n, pages)
                  : read_at(h, start, font, n);
    if (ok && valid(font, n)) return font;
    memory(FREE, font, 0, pages);
    return 0;
}

// The SDK may ask several times. Store one process-local pointer, or a failure
// sentinel. Do not mark failure before the VC's FS session is initialized.
u8 *font_get(u8 *shared, const u32 *fs, u8 **state) {
    if (!*state && *fs) {
        u32 h = open_title(*fs);
        u8 *font = h ? load(h) : 0;
        if (h) close_file(h);
        *state = font ? font : (u8 *)1;
    }
    if ((u32)*state > 1) return *state;
    return shared ? shared + 128 : 0;
}
