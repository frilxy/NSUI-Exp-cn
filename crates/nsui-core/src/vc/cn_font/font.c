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
#define LOG "/nsui-vc-font.log"

// Scratch space reserved by the packer, zeroed once per process. Only fixed
// labels and result codes are logged; never dump buffers or memory addresses.
typedef struct {
    u8 *font;
    u32 rc, actual;
    char *cursor;
    char text[768];
} State;
_Static_assert(sizeof(State) == 784, "State must match mod.rs");

static void append(State *s, const char *str) {
    while (*str && s->cursor < s->text + sizeof s->text) *s->cursor++ = *str++;
}
static void number(State *s, const char *key, u32 x) {
    append(s, key);
    if (s->cursor > s->text + sizeof s->text - 11) return;
    append(s, "0x");
    for (int shift = 28; shift >= 0; shift -= 4)
        *s->cursor++ = "0123456789ABCDEF"[(x >> shift) & 15];
    *s->cursor++ = '\n';
}

extern u32 *commands(void);
extern int send(u32 handle);
extern void release(u32 handle);
extern u8 *memory(u32 op, u8 *addr, u32 zero, u32 size, u32 *rc);

static int request(State *s, u32 h) {
    int rc = send(h);
    if (rc >= 0) rc = (int)commands()[1];
    s->rc = rc;
    return rc >= 0;
}

static u32 open_file(State *s, u32 fs, int nand, u32 flags, int log) {
    static const u32 title[] = {0x14102, 0x4009b, 0, 0};
    static const u32 romfs[5] = {0};
    u32 *c = commands();
    c[0] = 0x8030204; // FSUSER_OpenFileDirectly
    c[1] = 0;
    c[2] = nand ? 0x2345678a : 9;
    c[3] = nand ? 2 : 1;
    c[4] = nand ? sizeof title : 1;
    c[5] = nand ? 2 : 3;
    c[6] = nand ? sizeof romfs : log ? sizeof LOG : sizeof CACHE;
    c[7] = flags;
    c[8] = 0;
    c[9] = (c[4] << 14) | 0x802;
    c[10] = (u32)(nand ? title : romfs);
    c[11] = (c[6] << 14) | 2;
    c[12] = nand ? (u32)romfs : log ? (u32)LOG : (u32)CACHE;
    return request(s, fs) ? c[3] : 0;
}

static void close_file(u32 h) {
    commands()[0] = 0x8080000;
    send(h);
    release(h);
}

static int transfer(State *s, u32 h, u32 off, void *data, u32 n, int write) {
    u32 *c = commands();
    c[0] = write ? 0x8030102 : 0x80200c2;
    c[1] = off;
    c[2] = 0;
    c[3] = n;
    c[4] = 1; // flush writes
    c[4 + write] = (n << 4) | (write ? 10 : 12);
    c[5 + write] = (u32)data;
    s->actual = 0;
    if (!request(s, h)) return 0;
    s->actual = c[2];
    return s->actual == n;
}

// Level 3 RomFS. Follow the root's file list, not a fixed offset in the CFA.
static int locate(State *s, u32 h, u32 *start, u32 *length) {
    u32 hdr[10], file[24], at;
    const char *name = "cbf_zh-Hans-CN.bcfnt.lz";
    if (!transfer(s, h, 0, hdr, sizeof hdr, 0) || hdr[0] != 40 ||
        !transfer(s, h, hdr[3] + 12, &at, 4, 0)) return 0;
    for (int count = 0; count < 64 && at < hdr[8]; count++) {
        if (!transfer(s, h, hdr[7] + at, file, sizeof file, 0)) return 0;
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

typedef struct { u32 h, off, left, pos, end; u8 *buf; State *state; } Input;
static int next(Input *in) {
    if (in->pos == in->end) {
        u32 n = in->left < BLOCK ? in->left : BLOCK;
        if (!n || !transfer(in->state, in->h, in->off, in->buf, n, 0)) return -1;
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

static int valid(const u8 *p, u32 size, u32 *bad) {
    *bad = 0;
    if (WORD(p) != CFNT || WORD(p+4) != 0x14feff || WORD(p+8) != 0x3000000 ||
        WORD(p+12) != size || WORD(p+20) != 0x464e4946) return 0;
    // Follow the same block chain as ResFont. Each link points eight bytes
    // past its block header. Only accept the stock FINF/TGLP/CWDH/CMAP layout.
    u32 at = 20, blocks = HALF(p+16), width = 0, map = 0, glyphs = 0;
    for (u32 i = 0; i < blocks; i++) {
        *bad = at;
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

// Called only after validation. Report missing mappings as FFFF, so a wrong
// but structurally valid font is distinguishable from the fallback path.
static u32 glyph(const u8 *p, u32 cp) {
    for (u32 off = WORD(p+44); off; off = WORD(p+off+8)) {
        const u8 *m = p+off;
        if (cp < HALF(m) || cp > HALF(m+2)) continue;
        u32 count = HALF(m+12), delta = cp-HALF(m);
        if (!HALF(m+4)) return count+delta;
        if (HALF(m+4) == 1) return HALF(m+12+2*delta);
        for (u32 i = 0; i < count; i++)
            if (HALF(m+14+4*i) == cp) return HALF(m+16+4*i);
    }
    return 0xffff;
}

static void store(State *s, u32 fs, u8 *font, u32 n) {
    u32 h = open_file(s, fs, 0, 6, 0);
    number(s, "save.open=", s->rc);
    if (!h) return;
    // Commit the checksum last. Short/interrupted writes never count as hits.
    u32 header[] = {0x3143534e, n, checksum(font, n)};
    if (transfer(s, h, sizeof header, font, n, 1) && transfer(s, h, 0, header, sizeof header, 1))
        append(s, "save=ok\n");
    else {
        number(s, "save.failed=", s->rc);
        number(s, "save.actual=", s->actual);
    }
    close_file(h);
}

static u8 *load(State *s, u32 fs, int nand) {
    u32 h = open_file(s, fs, nand, 1, 0);
    number(s, nand ? "title.open=" : "cache.open=", s->rc);
    if (!h) return 0;
    u32 start = 0, length = 0, head[4], n, skip = 0, bad;
    u8 *font = 0;
    const char *stage = "romfs";
    if (nand && !locate(s, h, &start, &length)) goto done;
    stage = "read-header";
    if (!transfer(s, h, start, head, sizeof head, 0)) goto done;
    number(s, "header=", head[0]);
    stage = "format";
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
    number(s, "size=", n);
    stage = "size";
    if (n < 128 || n > LIMIT) goto done;
    u32 pages = (n + 4095) & ~4095u;
    u32 bytes = pages + (skip ? BLOCK : 0);
    stage = "linear-alloc";
    font = memory(0x10003, 0, 0, bytes, &s->rc); // MEMOP_ALLOC_LINEAR, GPU readable
    number(s, "alloc=", s->rc);
    if (!font) goto done;
    Input in = {h, start+skip, length-skip, 0, 0, font+pages, s};
    stage = skip ? "lz11" : "read-data";
    if (!(skip ? unpack(&in, font, n) : transfer(s, h, start, font, n, 0))) goto invalid;
    if (skip) append(s, "lz11=ok\n");
    stage = "cfnt";
    if (!valid(font, n, &bad)) {
        number(s, "bad.block=", bad);
        goto invalid;
    }
    stage = "checksum";
    if (!nand && checksum(font, n) != head[2]) goto invalid;
    append(s, "cfnt=ok\n");
    number(s, "U+8FDB=", glyph(font, 0x8fdb));
    number(s, "U+5355=", glyph(font, 0x5355));
    if (nand) store(s, fs, font, n);
    goto done;
invalid:
    memory(1, font, 0, bytes, 0);
    font = 0;
done:
    if (!font) {
        append(s, "failed="); append(s, stage);
        number(s, "\nrc=", s->rc);
        number(s, "last.io.bytes=", s->actual);
    }
    close_file(h);
    return font;
}

u8 *font_get(u8 *shared, u32 *fs, State *s) {
    if (!s->font && *fs) {
        s->cursor = s->text;
        append(s, "NSUI VC font rc2\ntitle=0004009B00014102\n");
        u8 *font = load(s, *fs, 0);
        if (font) append(s, "selected=cache\n");
        else {
            font = load(s, *fs, 1);
            append(s, font ? "selected=title\n" : "selected=system\n");
        }
        s->font = font ? font : (u8 *)1;
        // A failed log write must never prevent returning the chosen font.
        u32 h = open_file(s, *fs, 0, 6, 1);
        if (h) {
            u32 *c = commands();
            c[0] = 0x8050080; c[1] = 0; c[2] = 0; // truncate previous launch
            send(h);
            transfer(s, h, 0, s->text, s->cursor - s->text, 1);
            close_file(h);
        }
    }
    if ((u32)s->font > 1) return s->font;
    return shared ? shared + 128 : 0;
}
