/* The host owns the FAT chain throughout guest execution (single-task DOS).
 * A guest offset can address only a sector belonging to its fixed image. */
#include "fat16.h"
#include "disk.h"
#include "files.h"
#include <string.h>
#define SECTORS 1024
static unsigned long sectors[SECTORS];
static unsigned block, word, dirty, error, present, readonly;
unsigned ri_read(unsigned bank,unsigned off);
void ri_write(unsigned bank,unsigned off,unsigned value);

int ri_disk_mount(void) {
    static Fat16Fs fs;
    static Fat16DirEnt ent;
    unsigned cluster, i, count=0, j;
    int rc;
    unsigned long base;
    if (fat16_mount(&fs)) return -1;
    rc=fat16_lookup(&fs,0,"RIPPLE1.DSK",&ent);
    if (rc==FAT16_ERR_NOTFOUND) return 0;
    if (rc) return -1;
    if ((ent.attr & FAT16_ATTR_DIR) || ent.size!=524288UL || fs.bytes_per_sec!=512) return -1;
    readonly=ent.attr & FAT16_ATTR_READONLY;
    cluster=ent.cluster;
    while (count<SECTORS) {
        if (cluster<2 || cluster>=0xfff0u) return -1;
        base=fat16_cluster_off(&fs,cluster);
        if (base<fs.data_offset || base/512+fs.sec_per_clus>fs.total_secs) return -1;
        for (j=0;j<count;j+=fs.sec_per_clus) if (sectors[j]==base) return -1;
        for (i=0;i<fs.sec_per_clus && count<SECTORS;++i) {
            sectors[count++]=base;
            base+=512;
        }
        cluster=fat16_fat_next(&fs,cluster);
    }
    if (!fat16_is_eof(cluster)) return -1;
    present=1;
    return 0;
}
unsigned ri_disk_present(void) { return present; }
static unsigned long physical(unsigned long pos) {
    return sectors[(unsigned)(pos>>9)] + ((unsigned)pos & 511);
}
static unsigned data_word(unsigned write,unsigned value) {
    unsigned cursor=word++;
    unsigned long pos;
    if (!present || block>=8 || (write && readonly)) { error=16; return 0; }
    if (cursor>=32768u) return 0;
    pos=physical(((unsigned long)block<<16) + 2UL*cursor);
    ri_write(0,17,(unsigned)(pos>>16));
    ri_write(0,18,(unsigned)pos>>1);
    if (!write) return ri_read(0,19);
    ri_write(0,19,value);
    dirty |= 1u<<block;
    return 0;
}
unsigned ri_disk_read(unsigned addr) {
    if (addr==17) return block;
    if (addr==18) return word;
    if (addr==19) return data_word(0,0);
    return error | ((block<8 && (dirty & (1u<<block))) ? 2 : 0);
}
void ri_disk_write(unsigned addr,unsigned value) {
    if (addr==17) block=value;
    else if (addr==18) word=value;
    else if (addr==19) data_word(1,value);
    else {
        if (value&16) error=0;
        if (value&12) {
            ri_write(0,20,8);
            if (ri_read(0,20)&16) error=16;
            else if (value&8) dirty=0;
            else if (block<8) dirty &= ~(1u<<block);
        }
    }
}
unsigned ri_disk_dma(unsigned write,unsigned *d) {
    unsigned n=d[6],i,width=d[8]==0 ? 2 : 1;
    unsigned bank=40+d[4],off=d[5],v;
    unsigned long pos=((unsigned long)d[3]<<16)|d[2];
    if (!present) return 7;
    if (write && readonly) return 10;
    if (d[8]>1) return 3;
    if (pos>524288UL || (unsigned long)n*width>524288UL-pos) return 4;
    for (i=0;i<n;++i) {
        if (write) {
            v=ri_read(bank,off);
            dirty |= 1u<<(unsigned)(pos>>16);
            disk_write8(physical(pos++),v&255);
            if (width==2) {
                dirty |= 1u<<(unsigned)(pos>>16);
                disk_write8(physical(pos++),v>>8);
            }
        } else {
            v=disk_read8(physical(pos++));
            if (width==2) v |= disk_read8(physical(pos++))<<8;
            ri_write(bank,off,v);
        }
        if (++off==64000u) { off=0; ++bank; }
    }
    return 0;
}
