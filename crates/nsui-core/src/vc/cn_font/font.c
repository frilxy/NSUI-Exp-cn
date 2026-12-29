// Freestanding ARM11 code. The VC's ResFont loader relocates CFNT in place.
// Only store the original, unrelocated bytes on SD.
typedef unsigned char u8;
typedef unsigned short u16;
typedef unsigned int u32;
#define WORD(p) (*(const u32 *)(p))
#define HALF(p) (*(const u16 *)(p))
#define CFNT 0x544e4643u
#define BLOCK 32768u
#define LIMIT 0x400000u
#define MAGIC 0x43464433u // 3DFC
#define V1 0x00200001u    // 32-byte header, version 1
#define LO 0x14102u
#define HI 0x4009bu
// The exporter supplies paths, CRC table and labels in the writable data page.
enum { D3DS, ROOT, CACHE_DIR, LOG_DIR, CACHE, TMP, BAK, LOG };
enum { DELETE = 0x8040142, MKDIR = 0x8090182, RENAME = 0x8050244, OPEN = 0x80201c2 };
typedef struct {
    u8 *font;
    u32 fs, lo, hi, rc, actual, protect, replace;
    u32 crc[256];
    char paths[8][40];
    char text[12][32];
    char labels[18][16];
} State;
_Static_assert(sizeof(State) == 2048, "State must match mod.rs");

enum { APP, TITLE, SD, HIT, NAND, ALLOC, SIZE, BAD, JIN, DAN, SAVE, SOURCE };
static void number(State *s, int row, u32 x) {
    s->text[row][16] = '0'; s->text[row][17] = 'x';
    for (int i = 0; i < 8; i++, x >>= 4)
        s->text[row][25-i] = "0123456789ABCDEF"[x & 15];
}
// Label order is shared with the Rust state initializer.
enum { ROMFS, READ_HEADER, UNSUPPORTED, FORMAT, WRONG_TITLE, FILE_SIZE,
       LZ_HEADER, BAD_SIZE, LINEAR, LZ, READ, CRC, CFNT_BAD, OK, FAILED, SYSTEM, FROM_CACHE, FROM_TITLE };
static void status(State *s, int row, int code) {
    for (int i=0; i<15; i++) s->text[row][16+i] = s->labels[code][i];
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

static u32 open_title(State *s) {
    static const u32 title[] = {LO, HI, 0, 0}, romfs[5] = {0};
    u32 *c = commands();
    c[0] = 0x8030204; // FSUSER_OpenFileDirectly
    c[1] = 0; c[2] = 0x2345678a;
    c[3] = 2; c[4] = sizeof title;
    c[5] = 2; c[6] = sizeof romfs;
    c[7] = 1; c[8] = 0;
    c[9] = (sizeof title << 14) | 0x802; c[10] = (u32)title;
    c[11] = (sizeof romfs << 14) | 2; c[12] = (u32)romfs;
    return request(s, s->fs) ? c[3] : 0;
}

// SD archive operations share an ASCII path descriptor. For rename, descriptors
// use static slots 1 and 2 rather than the single-path slot 0.
static void path(State *s, u32 *a, u32 *desc, int id, u32 slot) {
    const char *p = s->paths[id];
    u32 n = 0;
    while (p[n++]) {}
    a[0] = s->lo; a[1] = s->hi; a[2] = 3; a[3] = n;
    desc[0] = (n << 14) | (slot << 10) | 2; desc[1] = (u32)p;
}
static u32 sd(State *s, u32 op, int id, u32 arg) {
    u32 *c = commands();
    c[0] = op; c[1] = 0; c[6] = arg; c[7] = 0;
    path(s, c+2, c+1+((op>>6)&63), id, op == RENAME);
    if (op == RENAME) path(s, c+6, c+12, arg, 2);
    if (!request(s, s->fs)) return 0;
    return op == OPEN ? c[3] : 1;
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

static u32 checksum(State *s, const u8 *p, u32 n) {
    u32 v = ~0u;
    while (n--) v = (v >> 8) ^ s->crc[(u8)(v ^ *p++)];
    return ~v;
}

static int valid(const u8 *p, u32 size, u32 *bad) {
    *bad = 0;
    if (WORD(p) != CFNT || WORD(p+4) != 0x14feff || WORD(p+8) != 0x3000000 ||
        WORD(p+12) != size || WORD(p+20) != 0x464e4946) return 0;
    // Follow the same block chain as ResFont. Each link points eight bytes
    // past its block header. Only accept the stock FINF/TGLP/CWDH/CMAP layout.
    u32 at = 20, blocks = WORD(p+16), width = 0, map = 0, glyphs = 0;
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

static int truncate_file(State *s, u32 h) {
    u32 *c = commands();
    c[0] = 0x8050080; c[1] = 0; c[2] = 0;
    return request(s, h);
}

// Verify staged bytes with the same scratch buffer used by the LZ11 decoder.
static int store(State *s, u8 *font, u32 n, u8 *buf) {
    u32 header[] = {MAGIC, V1, LO, HI, n, checksum(s, font, n), 0, 0};
    u32 h = sd(s, OPEN, TMP, 7);
    if (!h) return 0;
    int ok = truncate_file(s,h) && transfer(s,h,0,header,32,1) &&
             transfer(s,h,32,font,n,1) && transfer(s,h,0,buf,32,0);
    for (u32 i=0; ok && i<8; i++) ok = WORD(buf+i*4) == header[i];
    for (u32 pos=0; ok && pos<n; pos+=BLOCK) {
        u32 len = n-pos < BLOCK ? n-pos : BLOCK;
        ok = transfer(s,h,32+pos,buf,len,0);
        for (u32 j=0; ok && j<len; j++) ok = font[pos+j] == buf[j];
    }
    close_file(h);
    if (!ok) return 0;
    if (s->replace) {
        sd(s, DELETE, BAK, 0);
        if (!sd(s, RENAME, CACHE, BAK)) return 0;
    }
    if (!sd(s, RENAME, TMP, CACHE)) {
        if (s->replace) sd(s, RENAME, BAK, CACHE);
        return 0;
    }
    sd(s, DELETE, BAK, 0);
    return 1;
}

static u8 *load(State *s, int nand) {
    u32 h = nand ? open_title(s) : sd(s, OPEN, CACHE, 1);
    int row = nand ? NAND : HIT;
    if (!nand) {
        s->replace = h != 0;
        // Only look for an interrupted replacement on FS NotFound. Never
        // overwrite a file whose version we could not read due to an I/O error.
        if (!h && ((s->rc >> 21) & 63) == 4) h = sd(s, OPEN, BAK, 1);
        if (!h && ((s->rc >> 21) & 63) != 4) s->protect = 1;
    }
    if (!h) { number(s,row,s->rc); return 0; }
    u32 start = 0, length = 0, head[8], n, skip = 0, bad;
    u8 *font = 0;
    int stage = ROMFS;
    if (nand && !locate(s, h, &start, &length)) goto done;
    stage = READ_HEADER;
    int full = transfer(s, h, start, head, sizeof head, 0);
    if (!nand) {
        if ((int)s->rc < 0) { s->protect = 1; goto done; }
        if (s->actual >= 6 && head[0] == MAGIC && (HALF(head+1) > 1 ||
            (full && (head[6] || head[7])))) {
            s->protect = 1; stage = UNSUPPORTED; goto done;
        }
        stage = FORMAT;
        if (!full || head[0] != MAGIC || head[1] != V1) goto done;
        stage = WRONG_TITLE;
        if (head[2] != LO || head[3] != HI) goto done;
        n = head[4]; start = 32;
        u32 *c = commands();
        c[0] = 0x8040000;
        stage = FILE_SIZE;
        if (!request(s,h) || c[3] || c[2] != start+n) goto done;
    } else if (!full) goto done;
    else if (head[0] == CFNT) n = length;
    else {
        stage = LZ_HEADER;
        if ((head[0] & 255) != 17) goto done;
        n = head[0] >> 8;
        skip = n ? 4 : 8;
        if (!n) n = head[1];
        if (length <= skip) goto done;
    }
    number(s,SIZE,n);
    stage = BAD_SIZE;
    if (n < 128 || n > LIMIT) goto done;
    u32 pages = (n + 4095) & ~4095u;
    u32 bytes = pages + (nand ? BLOCK : 0);
    stage = LINEAR;
    font = memory(0x10003, 0, 0, bytes, &s->rc);
    number(s,ALLOC,s->rc);
    if (!font) goto done;
    Input in = {h, start+skip, length-skip, 0, 0, font+pages, s};
    stage = skip ? LZ : READ;
    if (!(skip ? unpack(&in, font, n) : transfer(s, h, start, font, n, 0))) goto invalid;
    stage = CRC;
    if (!nand && checksum(s,font,n) != head[5]) goto invalid;
    stage = CFNT_BAD;
    if (!valid(font, n, &bad)) { number(s,BAD,bad); goto invalid; }
    number(s,JIN,glyph(font,0x8fdb)); number(s,DAN,glyph(font,0x5355));
    stage = OK;
    goto done;
invalid:
    memory(1, font, 0, bytes, 0);
    font = 0;
done:
    close_file(h);
    if (!font) number(s,SD,s->rc);
    status(s,row,stage);
    if (font && !nand && !s->replace) sd(s, RENAME, BAK, CACHE);
    if (font && nand && !s->protect) {
        int ok = store(s,font,n,font+pages);
        if (!ok) { number(s,SD,s->rc); sd(s, DELETE, TMP, 0); }
        status(s,SAVE,ok ? OK : FAILED);
    }
    return font;
}

u8 *font_get(u8 *shared, u32 *fs, State *s) {
    if (!s->font && *fs) {
        s->fs = *fs;
        u32 *c = commands();
        c[0] = 0x80c00c2; c[1] = 9; c[2] = 1; c[3] = 1;
        c[4] = 0x4002; c[5] = (u32)s;
        int mounted = request(s,*fs);
        u8 *font = 0;
        if (mounted) {
            s->lo = c[2]; s->hi = c[3];
            for (int i = D3DS; i <= LOG_DIR; ++i) sd(s,MKDIR,i,0);
            font = load(s,0);
        } else s->protect = 1;
        if (font) status(s,SOURCE,FROM_CACHE);
        else {
            font = load(s,1);
            status(s,SOURCE,font ? FROM_TITLE : SYSTEM);
        }
        s->font = font ? font : (u8 *)1;
        if (mounted) {
            u32 h = sd(s,OPEN,LOG,6);
            if (h) {
                truncate_file(s,h);
                transfer(s,h,0,s->text,sizeof s->text,1);
                close_file(h);
            }
            c[0] = 0x80e0080; c[1] = s->lo; c[2] = s->hi;
            send(*fs);
        }
    }
    if ((u32)s->font > 1) return s->font;
    return shared ? shared + 128 : 0;
}
