/* RVM renders from physical bank zero. Preserve the DOS page while lending it
 * to TEXT40, and expose only the RGB device aperture to a guest drawing by hand. */
static unsigned mode, resolution, rgb_end, old_mode, old_resolution;
static unsigned text_backup[1000];
static void invalidate_bank(unsigned code);
static void aperture(unsigned end) {
    unsigned page, last=end>rgb_end ? end : rgb_end;
    for (page=1;page*512u<last && page<125;++page)
        ri_write(TABLE,3072+page*4+2,page*512u<end ? 0 : 23);
    rgb_end=end;
    invalidate_bank(0);
    ri_flush(1);
}
static void video_mode(unsigned value) {
    unsigned i;
    unsigned long pixels;
    if (value==mode) return;
    if (value>4) { fault="invalid display mode"; return; }
    pixels=(unsigned long)(resolution>>8)*(resolution&255);
    if (value==3 && (!pixels || pixels>31984UL)) { fault="invalid display resolution"; return; }
    if (mode==3) ri_write(0,6,1); /* Release the framebuffer before saving DOS cells. */
    if (mode==2) for (i=0;i<1000;++i) ri_write(0,32+i,text_backup[i]);
    if (value==2) {
        for (i=0;i<1000;++i) text_backup[i]=ri_read(0,32+i);
    }
    if (mode==3 || value==3) aperture(value==3 ? (unsigned)(32+2*pixels) : 0);
    ri_write(0,16,resolution);
    ri_write(0,6,value);
    mode=value;
}
static void video_attach(void) {
    unsigned i;
    old_mode=mode=ri_read(0,6);
    old_resolution=resolution=ri_read(0,16);
    if (mode==2) for (i=0;i<1000;++i) text_backup[i]=ri_read(0,32+i);
}
static void video_detach(void) {
    resolution=old_resolution;
    video_mode(old_mode);
    ri_write(0,16,old_resolution);
}
static void video_control(unsigned addr,unsigned value) {
    unsigned i;
    if (addr==6) video_mode(value);
    else if (addr==16) resolution=value;
    else if (addr==8) {
        if (value&2) for (i=32;i<1032;++i) ri_write(DATA,i,0);
        ri_write(0,8,value&1);
    } else if (addr==9 && value) {
        if (mode==2) for (i=32;i<1032;++i) ri_write(0,i,ri_read(DATA,i));
        ri_write(0,9,value);
    }
}
