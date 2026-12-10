/* One native user-mode guest. All privileged peripheral access is mediated here.
 * INT21 is only callable before takeover and after returning the vector to DOS. */
#include <stdio.h>
#include <string.h>
#include "files.h"

#define CELLS 64000u
#define CODE 6
#define DATA 40
#define TAPE 44
#define TAPE_BANKS 9
#define TABLE 53
#define RECORD 55
#define PC 1
#define PCB 2
#define X0 11
#define REGS 32
#define FRAME 0x100
enum { NEXT, RUNNING, ONE_STEP, EXIT_GUEST };

unsigned ri_read(unsigned bank, unsigned addr);
void ri_write(unsigned bank, unsigned addr, unsigned value);
void ri_clear(void);
void ri_install(void);
void ri_enter(void);
void ri_fetch(unsigned bank, unsigned addr, unsigned *ins);
void ri_deposit(unsigned bank, unsigned addr, unsigned *ins);

void ri_flush(unsigned flags);
int ri_disk_mount(void);
unsigned ri_disk_read(unsigned addr);
void ri_disk_write(unsigned addr,unsigned value);
unsigned ri_disk_present(void);
unsigned ri_disk_dma(unsigned write,unsigned *d);
static RosFile file;
static unsigned tape_banks, tape_tail, tape_bank, tape_pos, mounted, motor;
/* D55..63 stage output. Only motor-off advances the publish boundary. */
static char record_name[ROS_PATH];
static unsigned written_banks, written_tail, write_bank, write_off;
static unsigned long clock_ticks, clock_ms;
static unsigned clock_fraction;
static unsigned visiting, reason, stepping, status, descriptor_bank, descriptor_off;
static unsigned pending[256], head, queued, line_ready;
static unsigned stop_requested, reset_requested;
static unsigned fault_bank, fault_pc, fault_cause, fault_address, fault_space;
static char *fault;

/* The virtual controller has its own interrupt frame. The physical frame and
 * stack stay exclusively with rOS, even inside a visitor's interrupt handler. */
typedef struct {
    unsigned pending, enable, cause, ack, vector_bank, vector_pc;
    unsigned stack_bank, stack_top, epc, epcb, saved_enable, sb, sp, fp;
    unsigned long period, left;
} GuestIrq;
static GuestIrq controller, stopped_controller;
static unsigned timer_restarted;
#include "display.inc"
#include "nested.inc"
unsigned ri_extensions(void);

static unsigned control_read(unsigned csr) {
    switch (csr) {
    case 0: return controller.epc;
    case 1: return controller.epcb;
    case 2: return controller.saved_enable;
    case 3: return (unsigned)controller.period;
    case 4: return controller.period >> 16;
    case 5: return controller.stack_bank;
    case 6: return controller.stack_top;
    case 7: return controller.sb;
    case 8: return controller.sp;
    case 9: return controller.fp;
    case 10: return controller.pending;
    case 11: return 2;
    }
    if (csr==12) return 1;
    if (csr==28) return 7;
    if (csr>=13 && csr<=27) return inner.csr[csr];
    fault="guest control register is unavailable";
    return 0;
}

static void control_write(unsigned csr, unsigned value) {
    if ((csr<=2 || (csr>=7 && csr<=9)) && !controller.cause) {
        fault="no guest interrupt frame"; return;
    }
    if ((csr>=13 && csr<=21) || csr==25 || csr==27) {
        if ((csr==13 && value>3) || (csr==25 && (!controller.cause || value>1 ||
            (value && !(inner.csr[13]&1)))) || (csr==27 && value>3)) {
            fault="invalid guest map control"; return;
        }
        if (csr!=27) inner.csr[csr]=value;
        if (csr!=27 || value) select_maps();
        return;
    }
    switch (csr) {
    case 0: controller.epc=value; break;
    case 1: controller.epcb=value; break;
    case 2: controller.saved_enable=value; break;
    case 3: case 4:
        if (csr==3) controller.period=(controller.period & 0xffff0000UL) | value;
        else controller.period=(controller.period & 65535UL) | ((unsigned long)value << 16);
        controller.left=controller.period;
        timer_restarted=1;
        break;
    case 5:
        if (!value || value>=4) fault="invalid guest interrupt stack bank";
        else controller.stack_bank=value;
        break;
    case 6:
        if (value && (value>=CELLS || !controller.stack_bank)) fault="invalid guest interrupt stack top";
        else controller.stack_top=value;
        break;
    case 7: controller.sb=value; break;
    case 8: controller.sp=value; break;
    case 9: controller.fp=value; break;
    case 10: controller.pending &= ~value; break;
    default: fault="guest control register is unavailable";
    }
}

static void interrupt_return(unsigned *r) {
    if (!controller.cause) { fault="IRET outside a guest interrupt"; return; }
    if (!controller.ack) controller.pending |= 1u << (controller.cause-1);
    r[PC]=controller.epc; r[PCB]=controller.epcb; r[28]=controller.sb;
    r[29]=controller.sp; r[30]=controller.fp;
    controller.enable=controller.saved_enable;
    inner.csr[26]=inner.csr[25];
    inner.csr[22]=inner.csr[23]=inner.csr[24]=inner.csr[25]=0;
    if (inner.csr[26] || (inner.csr[13]&2)) select_maps();
    controller.cause=controller.ack=0;
    controller.epc=controller.epcb=controller.sb=controller.sp=controller.fp=controller.saved_enable=0;
}

static void interrupt_boundary(unsigned *r) {
    unsigned mask, bit;
    if (controller.period && !timer_restarted && --controller.left==0) {
        controller.pending |= 2;
        controller.left=controller.period;
    }
    timer_restarted=0;
    mask=controller.pending & controller.enable;
    if (!mask || controller.cause) return;
    bit=1;
    controller.cause=1;
    while (!(mask & bit)) { bit <<= 1; ++controller.cause; }
    controller.pending &= ~bit;
    controller.ack=0;
    controller.epc=r[PC]; controller.epcb=r[PCB]; controller.saved_enable=controller.enable;
    controller.sb=r[28]; controller.sp=r[29]; controller.fp=r[30];
    if (controller.stack_top) {
        r[28]=controller.stack_bank; r[29]=controller.stack_top; r[30]=controller.stack_top;
    }
    inner.csr[25]=inner.csr[26];
    if (inner.csr[26]) { inner.csr[26]=0; select_maps(); }
    r[PCB]=controller.vector_bank; r[PC]=controller.vector_pc;
}

static unsigned schedule(void) {
    if (!visiting) return NEXT;
    return (stepping || controller.period) ? ONE_STEP : RUNNING;
}

/* The cassette bytes occupy application scratch banks, outside all guest maps. */
static int select_cwd(void) {
    RosContext context;
    int rc;
    context.op=FS_CONTEXT_GET;
    if (ros_context(&context)) return FS_DISK;
    file.cwd=0;
    strcpy(file.src,context.cwd);
    file.op=FS_STAT;
    rc=ros_file(&file);
    if (!rc) file.cwd=file.entry.cluster;
    return rc;
}

static int mount_record(char *name) {
    unsigned bank = tape_banks, pos = tape_tail, take, i;
    int n, rc;
    file.op=FS_STAT;
    strcpy(file.src, name);
    rc = ros_file(&file);
    if (rc < 0) return rc;
    if (file.entry.attr & FAT16_ATTR_DIR) return FAT16_ERR_ISDIR;
    if (file.entry.size > 64000UL * (TAPE_BANKS-bank) - pos) return FS_RANGE;
    file.op = FS_READ;
    file.offset = 0;
    while (file.offset < file.entry.size) {
        take = CELLS - pos;
        file.count = take < ROS_CHUNK ? take : ROS_CHUNK;
        n = ros_file(&file);
        if (n <= 0) return n < 0 ? n : FS_DISK;
        for (i=0; i<(unsigned)n; ++i) ri_write(TAPE+bank, pos+i, file.data[i]);
        file.offset += (unsigned)n;
        pos += (unsigned)n;
        if (pos == CELLS) { ++bank; pos = 0; }
    }
    mounted = 1;
    tape_banks = bank;
    tape_tail = pos;
    return 0;
}

static int at_end(void) { return tape_bank == tape_banks && tape_pos == tape_tail; }

static unsigned cassette(unsigned addr, unsigned op) {
    unsigned bank = DATA + descriptor_bank, value;
    if (op==0) {
        value = (mounted || record_name[0]) ? 1 : 0;
        if (mounted) value |= 2;
        if (record_name[0]) value |= 4;
        else if (mounted) value |= 16;
        if (motor) value |= 8;
        if ((mounted || record_name[0]) && at_end()) value |= 32;
        if (motor==1 && !at_end()) value |= 64;
        if (motor==2 && write_bank<TAPE_BANKS) value |= 128;
        ri_write(bank,addr,value);
        return 0;
    }
    if (op==3) {
        if (motor==2) { written_banks=write_bank; written_tail=write_off; }
        motor=0;
        return 0;
    }
    if (!mounted && !record_name[0]) return 11;
    if (op==2 || op==5) {
        if (!record_name[0]) return 13;
        if (op==2) {
            if (motor==1) return 12;
            if (!motor) { write_bank=written_banks; write_off=written_tail; motor=2; }
            return 0;
        }
        if (motor!=2) return 12;
        value=ri_read(bank,addr);
        if (value>255 || write_bank>=TAPE_BANKS) {
            motor=0; /* Discard this incomplete recording. */
            return value>255 ? 3 : 15;
        }
        ri_write(RECORD+write_bank,write_off,value);
        if (++write_off==CELLS) { ++write_bank; write_off=0; }
        return 0;
    }
    if (op==1) {
        if (!mounted || motor==2) return 12;
        motor=1;
        return 0;
    }
    if (op!=4) return 1;
    if (motor!=1) return 12;
    if (at_end()) return 14;
    ri_write(bank, addr, ri_read(TAPE+tape_bank,tape_pos));
    if (++tape_pos==CELLS) { ++tape_bank; tape_pos=0; }
    return 0;
}

/* Enter DOS only after restoring its interrupt vector. FS_CREATE has already
 * reserved a new name without replacement; publish complete records together. */
static int publish_recording(void) {
    unsigned bank, pos, end, i;
    int rc;
    if (!written_banks && !written_tail) {
        file.op=FS_ABORT;
        return ros_file(&file);
    }
    for (bank=0; bank<=written_banks; ++bank) {
        end=bank==written_banks ? written_tail : CELLS;
        for (pos=0; pos<end; pos+=file.count) {
            file.count=end-pos;
            if (file.count>ROS_CHUNK) file.count=ROS_CHUNK;
            for (i=0; i<file.count; ++i) file.data[i]=ri_read(RECORD+bank,pos+i);
            file.op=FS_WRITE;
            rc=ros_file(&file);
            if (rc) { file.op=FS_ABORT; ros_file(&file); return rc; }
        }
    }
    file.op=FS_CLOSE;
    return ros_file(&file);
}

#include "forms.inc"

static unsigned mailbox(unsigned cmd) {
    unsigned bank = DATA + descriptor_bank;
    unsigned length=form_length(cmd), hz, rc;
    if (!length) return 1;
    if (descriptor_bank>=4 || descriptor_off>CELLS-length || (!descriptor_bank && descriptor_off<32)) return 4;
    if (ri_read(bank,descriptor_off)!=1) return 2;
    if (ri_read(bank,descriptor_off+1)!=length) return 3;
    if (cmd==2) {
        ri_write(bank,descriptor_off+2,0x241f | (ri_disk_present() ? 0x200 : 0));
        ri_write(bank,descriptor_off+3,256);
        return 0;
    }
    if (cmd==0x400) return cassette(descriptor_off+3,ri_read(bank,descriptor_off+2));
    if (cmd!=3 && cmd!=4 && cmd!=10) return translated_form(cmd,length);
    /* These three commands contain no nested pointers. NEXT_TICK waits on
     * the physical clock. The tick count on the form begins at guest boot. */
    ri_write(0,27,bank);
    ri_write(0,28,descriptor_off);
    ri_write(0,29,cmd);
    rc=ri_read(0,30);
    if (rc || cmd==10) return rc;
    hz=ri_read(bank,descriptor_off+6);
    if (!hz) return 9;
    if (cmd==3) {
        unsigned long fraction=(unsigned long)clock_fraction+1000;
        ++clock_ticks;
        clock_ms+=fraction/hz;
        clock_fraction=fraction%hz;
    }
    ri_write(bank,descriptor_off+2,(unsigned)clock_ticks);
    ri_write(bank,descriptor_off+3,clock_ticks>>16);
    ri_write(bank,descriptor_off+4,(unsigned)clock_ms);
    ri_write(bank,descriptor_off+5,clock_ms>>16);
    return 0;
}

static void maps(void) {
    unsigned i, off;
    ri_write(TABLE,0,TABLE);    ri_write(TABLE,1,1024);
    ri_write(TABLE,512,TABLE);  ri_write(TABLE,513,2048);
    ri_write(TABLE,1024,TABLE); ri_write(TABLE,1025,3072); ri_write(TABLE,1026,55);
    for (i=1; i<4; ++i) {
        off=1024+4*i;
        ri_write(TABLE,off,DATA+i); ri_write(TABLE,off+2,23);
    }
    for (i=0; i<2; ++i) {
        off=2048+4*i;
        ri_write(TABLE,off,CODE+i); ri_write(TABLE,off+2,27);
    }
    /* Omit page 0 so the first 32 device cells trap. Its remaining cells
     * are normal guest RAM, backed by the corresponding offsets in DATA. */
    for (i=1; i<125; ++i) {
        off=3072+4*i;
        ri_write(TABLE,off,DATA); ri_write(TABLE,off+1,512*i); ri_write(TABLE,off+2,23);
    }
}

static void say(const char *s) { while (*s) putchar(*s++); }
static void hex4(unsigned n) {
    int shift;
    for (shift=12; shift>=0; shift-=4) putchar("0123456789ABCDEF"[(n>>shift)&15]);
}

int main(int argc, char **argv) {
    int rc, i;
    if (!(ri_extensions()&8)) { puts("RIPPLE1: update RVM for hosted MMU support"); return 1; }
    if (ri_disk_mount()<0) { puts("RIPPLE1: invalid RIPPLE1.DSK"); return 1; }
    video_attach();
    rc=select_cwd();
    if (rc) { puts(ros_file_error(rc)); return 1; }
    for (i=1; i<argc; ++i) {
        if (!strcmp(argv[i],"/REC") || !strcmp(argv[i],"/rec")) {
            if (i+2!=argc) goto usage;
            strcpy(record_name,argv[++i]);
            file.op=FS_CREATE;
            file.replace=0;
            strcpy(file.src,record_name);
            rc=ros_file(&file);
            if (rc) { say("RIPPLE1: "); puts(ros_file_error(rc)); return 1; }
            say("Recording to "); say(record_name); puts(" on return to DOS.");
            break;
        }
        if (!strcmp(argv[i],"/?")) goto usage;
        rc = mount_record(argv[i]);
        if (rc) { say("RIPPLE1: "); say(argv[i]); say(": "); puts(ros_file_error(rc)); return 1; }
        say("Mounted "); say(argv[i]); puts(" (read-only). G 0:4 loads the next record.");
    }
    puts("rOS keys: Ctrl-C or F5 stops visitor code. F6 or RESET restarts; Q returns to DOS.");
    ri_clear();
    maps();
    ri_install();
    ri_enter();
    return 0;
usage:
    puts("Usage: RIPPLE1 [cassette.RIT ...] [/REC new.RIT]");
    return 1;
}

/* r points to the complete guest register file on the private IRQ stack.
 * Words 32..34 are fault cause, bank and offset. Timer entry has cause zero. */
static void next_pc(unsigned *r) {
    if (r[PC]>=CELLS-1) { r[PC]=0; ++r[PCB]; }
    else ++r[PC];
}

static void suspend(unsigned *r, unsigned why, unsigned bank, unsigned pc) {
    unsigned i;
    for (i=0; i<REGS; ++i) ri_write(DATA+3,FRAME+i,r[i]);
    ri_write(DATA+3,FRAME+32,pc); ri_write(DATA+3,FRAME+33,bank);
    memcpy(&stopped_inner,&inner,sizeof(inner)); memset(&inner,0,sizeof(inner)); select_maps();
    memcpy(&stopped_controller,&controller,sizeof(controller));
    memset(&controller,0,sizeof(controller));
    visiting=0; stepping=0; reason=why; motor=0;
    for (i=0; i<REGS; ++i) r[i]=0;
    r[PC]=1; /* firmware stop vector */
}

static void resume(unsigned *r, unsigned step) {
    unsigned i;
    for (i=0; i<REGS; ++i) r[i]=ri_read(DATA+3,FRAME+i);
    memcpy(&inner,&stopped_inner,sizeof(inner)); select_maps();
    memcpy(&controller,&stopped_controller,sizeof(controller));
    visiting=1; stepping=step; reason=0;
}

static void warm_reset(unsigned *r) {
    unsigned i;
    ri_install();
    memset(&inner,0,sizeof(inner)); select_maps();
    memset(&controller,0,sizeof(controller));
    timer_restarted=0;
    for (i=0;i<34;++i) ri_write(DATA+3,FRAME+i,0);
    for (i=0;i<4;++i) ri_write(DATA+3,i,0);
    for (i=0;i<32;++i) { r[i]=0; ri_write(DATA,i,0); }
    visiting=0; reason=0; stepping=0; motor=0; queued=0; head=0; line_ready=0;
    status=0; descriptor_bank=0; descriptor_off=0;
    r[PC]=2;
}

/* The rOS serial console encodes a function key as one complete escape
 * sequence. A lone Esc or an unrelated sequence remains normal guest input.
 * Limit speculative reads to one line so typeahead after Q stays with DOS. */
static void poll_key(unsigned speculative) {
    unsigned bytes[5], n=0, i, c;
    if (!ri_read(0,3)) { line_ready=0; return; }
    if (speculative && line_ready) return;
    c=ri_read(0,2);
    if ((c==3 || c==29) && visiting) { stop_requested=1; return; }
    bytes[n++]=c;
    if (c==27) {
        while (n<5 && ri_read(0,3)) {
            c=ri_read(0,2);
            bytes[n++]=c;
            if ((n==2 && c!=91) || (n==3 && c!=49) || (n==4 && c!=53 && c!=55)) break;
        }
        if (n==5 && c==126) {
            if (bytes[3]==55) reset_requested=1;
            else if (visiting) stop_requested=1;
            return;
        }
    }
    for (i=0; i<n && queued<256; ++i) {
        pending[(head+queued)&255]=bytes[i];
        ++queued;
    }
    line_ready=(c==13 || c==10);
}

static unsigned input(void) {
    unsigned c;
    if (!queued) poll_key(0);
    if (!queued) return 0;
    c=pending[head];
    head=(head+1)&255; --queued;
    if (!queued) line_ready=0;
    return c;
}

static unsigned device_read(unsigned addr) {
    switch (addr) {
    case 0: return 0;
    case 1: return ri_read(0,1);
    case 2: return input();
    case 3: if (!queued) poll_key(0); return queued!=0;
    case 4: return ri_read(0,4);
    case 6: return mode;
    case 7: case 8: return ri_read(0,addr);
    case 16: return resolution;
    case 17: case 18: case 19: case 20: return ri_disk_read(addr);
    case 11: return reason;
    case 21: return controller.pending;
    case 22: return controller.enable;
    case 23: return controller.cause != 0;
    case 24: return controller.vector_bank;
    case 25: return controller.vector_pc;
    case 26: return controller.cause==17 ? 0 : controller.cause;
    case 27: return descriptor_bank;
    case 28: return descriptor_off;
    case 30: return status;
    case 31: return 1;
    }
    if (addr>=32 && addr<rgb_end) return ri_read(0,addr);
    return ri_read(DATA,addr);
}

static void device_write(unsigned addr, unsigned value) {
    switch (addr) {
    case 0: ri_write(0,0,value); break;
    case 5: ri_write(0,5,value); break;
    case 6: case 8: case 9: case 16: video_control(addr,value); break;
    case 17: case 18: case 19: case 20: ri_disk_write(addr,value); break;
    case 21: controller.pending |= value; break;
    case 22: controller.enable=value; break;
    case 23: if (value && controller.cause) controller.ack=1; break;
    case 24: controller.vector_bank=value; break;
    case 25: controller.vector_pc=value; break;
    case 27: descriptor_bank=value; break;
    case 28: descriptor_off=value; break;
    case 29: status=mailbox(value); break;
    }
    if (addr>=32 && addr<rgb_end) ri_write(0,addr,value);
    else ri_write(DATA,addr,value);
}

unsigned ri_handle(unsigned *r) {
    unsigned op[4], bank=r[PCB], pc=r[PC], addr=r[34], value, was_step=stepping, was_running=visiting;
    if (!r[32]) {
        if (visiting) poll_key(1);
    } else {
        GuestPage page;
        unsigned handled;
        op[0]=0;
        if (r[32]!=4 && r[32]!=1) {
            if (inner.csr[26]) {
                if (walk(bank,pc,1,8,&page)) ri_fetch(page.bank,page.base+(pc&511),op);
                else fault="invalid guest instruction mapping";
            } else if (bank<2 && (bank==0 || pc<CELLS))
                ri_fetch(CODE+bank+(pc>=CELLS),pc>=CELLS ? pc-CELLS : pc,op);
            else fault="guest instruction address is out of range";
        }
        handled=nested_fault(r,op);
        if (handled==1) return schedule();
        if (handled==2 || fault) goto boundary;
        if (r[32]==4) fault="guest instruction address is out of range";
        else if ((r[32]==2 || r[32]==3) && !r[33] && addr<CELLS && op[1]<32 &&
            op[0]==(r[32]==2 ? 0x11 : 0x12)) {
            if (r[32]==2) r[op[1]]=device_read(addr);
            else if (addr!=11) device_write(addr,r[op[1]]);
            else {
                value=r[op[1]];
                if (value==3 || value==6) {
                    if (reason) { resume(r,value==6); return schedule(); }
                } else if (value==4) { warm_reset(r); return NEXT; }
                else if (value==5) return EXIT_GUEST;
                else if (value==1) { visiting=1; reason=0; }
                else if (value==2) { visiting=0; reason=0; }
            }
            next_pc(r);
        } else if ((r[32]==2 || r[32]==3) && addr>=CELLS && r[33]<3 &&
                   op[0]==(r[32]==2 ? 0x11 : 0x12) && op[1]<32) {
            /* Bare Ripple I lays adjacent banks end-to-end, including the
             * 1,536 high offsets that the native user MMU would reject. */
            if (r[32]==2) r[op[1]]=ri_read(DATA+r[33]+1,addr-CELLS);
            else ri_write(DATA+r[33]+1,addr-CELLS,r[op[1]]);
            next_pc(r);
        } else if (r[32]==5) {
            switch (op[0]) {
            case 0: return EXIT_GUEST;
            case 0x19: next_pc(r); suspend(r,2,bank,pc); return NEXT;
            case 0x21:
                if (op[2]>=32 || op[3]>=32 || r[op[2]]>=2 || r[op[3]]>=CELLS)
                    fault="invalid code deposit";
                else ri_deposit(CODE+r[op[2]],r[op[3]],r+X0);
                break;
            case 0x22:
                interrupt_return(r);
                break;
            case 0x26:
                if (!(inner.csr[13]&1) || op[1] || op[2]>=32 || op[3]>=32) fault="invalid guest ENTERU";
                else {
                    unsigned dest=r[op[3]];
                    r[PCB]=r[op[2]]; r[PC]=dest; inner.csr[26]=1; select_maps();
                }
                break;
            case 0x23:
                if (op[1]>=32 || op[1]==PC || op[1]==PCB) fault="invalid CSRR destination";
                else r[op[1]]=control_read(op[2]);
                break;
            case 0x24:
                if (op[1]>=32) fault="invalid CSRW source";
                else control_write(op[2],r[op[1]]);
                break;
            default: fault="unsupported privileged instruction";
            }
            if (op[0]!=0x22 && op[0]!=0x26) next_pc(r);
        } else if (inner.csr[13]&1) exception(r);
        else fault="unmapped address or unsupported instruction";
        if (!fault && !was_step && was_running && visiting && !(r[32]==2 && (addr==2 || addr==3))) poll_key(1);
    }
boundary:
    if (fault) {
        fault_pc=pc; fault_bank=bank; fault_cause=r[32];
        fault_space=r[33]; fault_address=addr;
        return EXIT_GUEST;
    }
    if (was_running && visiting) {
        interrupt_boundary(r);
        if (was_step) suspend(r,3,r[PCB],r[PC]);
    }
    if (reset_requested) {
        reset_requested=0; stop_requested=0;
        warm_reset(r);
    } else if (stop_requested) {
        stop_requested=0;
        if (visiting) suspend(r,1,r[PCB],r[PC]);
    }
    r[0]=0;
    return schedule();
}

/* Called after switching the physical CPU and interrupt vector back to DOS. */
int ri_result(void) {
    int rc=0;
    video_detach();
    if (record_name[0]) {
        rc=publish_recording();
        if (rc) { say("Recording: "); puts(ros_file_error(rc)); }
        else if (written_banks || written_tail) { say("Saved "); puts(record_name); }
    }
    if (!fault) return rc!=0;
    say("RIPPLE1: "); say(fault); say(" at I "); hex4(fault_bank); putchar(58); hex4(fault_pc);
    say(" (trap "); hex4(fault_cause); say(", address "); hex4(fault_space); putchar(58);
    hex4(fault_address); puts(").");
    return 1;
}
