/* One active shadow bank per address space. A miss fills a hardware PTE and
 * retries the instruction. The inner machine's tables are always data RAM
 * belonging to Ripple I. Even a corrupt guest pointer cannot name DOS RAM. */
typedef struct { unsigned csr[29]; } MapState;
static MapState inner, stopped_inner;
typedef struct { unsigned bank, count, pages[125]; } ShadowBank;
static ShadowBank shadow[2];
void ri_roots(unsigned data,unsigned code,unsigned flags);
static void invalidate_bank(unsigned code) {
    ShadowBank *p=&shadow[code];
    if (p->count) {
        ri_write(TABLE,4096+512*code+2*(p->bank>>8),0);
        ri_write(TABLE,5120+1024*code+4*(p->bank&255)+2,0);
        while (p->count) {
            --p->count;
            ri_write(TABLE,7168+512*code+4*p->pages[p->count]+2,0);
        }
    }
}
static void select_maps(void) {
    unsigned user=inner.csr[26];
    unsigned window=(inner.csr[13]&3)==3;
    invalidate_bank(0); invalidate_bank(1);
    ri_roots(user || window ? 4096 : 0,user ? 4608 : 512,user ? 5 : 13);
}
static int entry(unsigned bank,unsigned base,unsigned index,unsigned *out,unsigned words) {
    unsigned i;
    unsigned long start=(unsigned long)bank*CELLS+base+index;
    if (!bank || bank>=4 || base>=CELLS || start+words>4UL*CELLS) return 0;
    bank=(unsigned)(start/CELLS); base=(unsigned)(start%CELLS);
    for (i=0;i<words;++i) {
        out[i]=ri_read(DATA+bank,base);
        if (++base==CELLS) { base=0; ++bank; }
    }
    return 1;
}
typedef struct { unsigned bank,base,flags; } GuestPage;
static int walk(unsigned bank,unsigned addr,unsigned code,unsigned permission,GuestPage *out) {
    unsigned e[4], flags,root=14+2*code;
    if (addr>=CELLS || !entry(inner.csr[root],inner.csr[root+1],2*(bank>>8),e,2)) return 0;
    if (!entry(e[0],e[1],4*(bank&255),e,4)) return 0;
    flags=e[2];
    if (e[3] || flags&~127u || !(flags&1)) return 0;
    if (flags&32) {
        if (!entry(e[0],e[1],4*(addr>>9),e,4)) return 0;
        if (e[3] || e[2]&~127u || (e[2]&33)!=1 || (e[1]&511)) return 0;
        flags &= e[2];
    } else {
        if (e[1]) return 0;
        e[1]=addr&~511u;
    }
    if (!e[0] || e[0]>=(code ? 2 : 4) || e[1]>=CELLS ||
        !(flags&permission) || (inner.csr[26] && !(flags&16))) return 0;
    out->bank=(code ? CODE : DATA)+e[0]; out->base=e[1]; out->flags=flags;
    return 1;
}
static void fill_page(unsigned bank,unsigned addr,unsigned code,GuestPage *v) {
    unsigned root=4096+512*code, leaf=5120+1024*code, pages=7168+512*code;
    unsigned r=root+2*(bank>>8),l=leaf+4*(bank&255),p=pages+4*(addr>>9);
    ShadowBank *s=&shadow[code];
    if (s->count && s->bank!=bank) invalidate_bank(code);
    if (!ri_read(TABLE,p+2)) {
        s->pages[s->count]=addr>>9;
        ++s->count;
    }
    s->bank=bank;
    ri_write(TABLE,r,TABLE); ri_write(TABLE,r+1,leaf);
    ri_write(TABLE,l,TABLE); ri_write(TABLE,l+1,pages); ri_write(TABLE,l+2,63);
    ri_write(TABLE,p,v->bank); ri_write(TABLE,p+1,v->base);
    ri_write(TABLE,p+2,(v->flags & 15)|16);
    ri_flush(code ? 3 : 1);
}
static void exception(unsigned *r) {
    if (!(inner.csr[13]&1) || controller.cause || !controller.stack_top) {
        fault="unhandled guest exception"; return;
    }
    controller.cause=17; controller.ack=1;
    controller.epc=r[PC]; controller.epcb=r[PCB]; controller.saved_enable=controller.enable;
    controller.sb=r[28]; controller.sp=r[29]; controller.fp=r[30];
    r[28]=controller.stack_bank; r[29]=r[30]=controller.stack_top;
    inner.csr[22]=r[32]; inner.csr[23]=r[33]; inner.csr[24]=r[34];
    inner.csr[25]=inner.csr[26]; inner.csr[26]=0;
    r[PCB]=inner.csr[20]; r[PC]=inner.csr[21];
    select_maps();
}
static unsigned mapped_window(unsigned bank) {
    return (inner.csr[13]&3)==3 && bank>=inner.csr[18] && bank<=inner.csr[19];
}
/* A shadow miss retries without retiring. LOADC to a second code page
 * completes here so that installing its page cannot evict its own opcode. */
static void next_pc(unsigned *r);
static unsigned nested_fault(unsigned *r,unsigned *op) {
    unsigned cause=r[32],bank=r[33],addr=r[34],user=inner.csr[26],code,perm;
    GuestPage v;
    if (cause==1 || (user && cause>=5)) {
        if (cause==5 && op[0]==0x23 && (op[2]==12 || op[2]==26 || op[2]==28)) return 0;
        exception(r); return 2;
    }
    if (cause<2 || cause>4) return 0;
    code=cause==4 || (cause==2 && op[0]==0x20);
    if (code && !user) return 0;
    perm=cause==4 ? 8 : cause==3 ? 4 : 2;
    if (user || mapped_window(bank)) {
        if (!walk(bank,addr,code,perm,&v)) { exception(r); return 2; }
    } else {
        if ((inner.csr[13]&3)!=3 || bank>=4 || addr>=CELLS ||
            (!bank && (addr<512 || (addr>>9)<((unsigned long)rgb_end+511)/512))) return 0;
        v.bank=DATA+bank; v.base=addr&~511u; v.flags=23;
    }
    if (code && cause==2) {
        ri_fetch(v.bank,v.base+(addr&511),r+X0);
        next_pc(r);
        return 2;
    }
    fill_page(bank,addr,code,&v);
    return 1;
}
