/* Translate pointers in a private copy of the form. A buffer can span guest
 * banks, but cannot reach the cassette, the host, or a command's own results. */
static unsigned valid_buffer(unsigned bank,unsigned off,unsigned long count,unsigned banks) {
    if (bank>=banks || off>=CELLS || (!bank && off<32 && banks==4)) return 0;
    return count<=(unsigned long)(banks-bank)*CELLS-off;
}
static unsigned overlapping(unsigned bank,unsigned off,unsigned long count,unsigned len) {
    unsigned long start=(unsigned long)bank*CELLS+off;
    unsigned long form=(unsigned long)descriptor_bank*CELLS+descriptor_off;
    return count && start<form+len && form<start+count;
}
static unsigned form_length(unsigned cmd) {
    switch(cmd) {
    case 1: case 3: case 4: case 14: case 0x304: return 8;
    case 5: return 10;
    case 6: return 28;
    case 2: case 7: case 10: case 0x400: return 4;
    case 0x300: case 0x301: case 0x302: case 0x303: return 12;
    default: return 0;
    }
}
static unsigned translated_form(unsigned cmd,unsigned len) {
    unsigned d[28], i, result, dest_code=0;
    unsigned bank=DATA+descriptor_bank;
    unsigned long count;
    for (i=0;i<len;++i) d[i]=ri_read(bank,descriptor_off+i);
    if (cmd==1) {
        if (mode!=4) return 5;
        if (!d[2] || !d[3] || d[4]<d[2] || d[7]) return 3;
        count=(unsigned long)(d[3]-1)*d[4]+d[2];
        if (!valid_buffer(d[5],d[6],count,4)) return 4;
        d[5]+=DATA;
    } else if (cmd==14) {
        if (d[4]>4096 || d[5] || d[6] || d[7]) return 3;
        if (!valid_buffer(d[2],d[3],d[4],4)) return 4;
        if (overlapping(d[2],d[3],d[4],len)) return 3;
        d[2]+=DATA;
    } else if (cmd==5) {
        if (!d[2] || d[2]>64 || d[9]) return 3;
        count=d[2]*20u;
        if (!valid_buffer(d[3],d[4],count,4)) return 4;
        if (overlapping(d[3],d[4],count,len)) return 3;
        d[3]+=DATA;
    } else if (cmd==0x304) {
        ri_write(bank,descriptor_off+2,(unsigned)256000UL);
        ri_write(bank,descriptor_off+3,256000UL>>16);
        ri_write(bank,descriptor_off+4,(unsigned)128000UL);
        ri_write(bank,descriptor_off+5,128000UL>>16);
        ri_write(bank,descriptor_off+6,CELLS); ri_write(bank,descriptor_off+7,0);
        return 0;
    } else if (cmd>=0x300 && cmd<=0x303) {
        if (d[9] || d[10] || d[11]) return 3;
        dest_code=cmd==0x302 && (d[8]==2 || d[8]==3);
        if (d[8]>1 && !dest_code) return 3;
        if (cmd==0x303 && d[8]) return 3;
        count=d[6];
        if (d[7] || count>(dest_code ? 8192u : 32768u)) return 4;
        if (!valid_buffer(d[4],d[5],count,dest_code ? 2 : 4)) return 4;
        if (!dest_code && cmd!=0x301 && overlapping(d[4],d[5],count,len)) return 3;
        if (cmd<=0x301) return ri_disk_dma(cmd==0x301,d);
        if (cmd==0x302) {
            if (!valid_buffer(d[2],d[3],count*(d[8]==2 ? 4 : d[8]==3 ? 8 : 1),4)) return 4;
            d[2]+=DATA;
        }
        d[4]+=dest_code ? CODE : DATA;
    }
    for (i=0;i<len;++i) ri_write(TABLE,62000+i,d[i]);
    ri_write(0,27,TABLE); ri_write(0,28,62000); ri_write(0,29,cmd);
    result=ri_read(0,30);
    if (cmd==14) ri_write(bank,descriptor_off+6,ri_read(TABLE,62006));
    if (result) return result;
    if (cmd==5 || cmd==6) {
        for (i=cmd==5 ? 5 : 2;i<len;++i) ri_write(bank,descriptor_off+i,ri_read(TABLE,62000+i));
    }
    return 0;
}
