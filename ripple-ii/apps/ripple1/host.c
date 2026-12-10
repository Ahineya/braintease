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

static RosFile file;
static unsigned tape_banks, tape_tail, tape_bank, tape_pos, mounted, motor;
static unsigned visiting, reason, stepping, status, descriptor_bank, descriptor_off;
static unsigned pending[256], head, queued, line_ready;
static unsigned stop_requested, reset_requested;
static unsigned fault_bank, fault_pc, fault_cause, fault_address, fault_space;
static char *fault;

/* The cassette bytes occupy application scratch banks, outside all guest maps. */
static int mount_record(char *name) {
    RosContext context;
    unsigned bank = 0, pos = 0, take, i;
    int n, rc;
    context.op = FS_CONTEXT_GET;
    if (ros_context(&context)) return FS_DISK;
    strcpy(file.src, context.cwd);
    file.op = FS_STAT;
    rc = ros_file(&file);
    if (rc < 0) return rc;
    file.cwd = file.entry.cluster;
    strcpy(file.src, name);
    rc = ros_file(&file);
    if (rc < 0) return rc;
    if (file.entry.attr & FAT16_ATTR_DIR) return FAT16_ERR_ISDIR;
    if (file.entry.size > 64000UL * TAPE_BANKS) return FS_RANGE;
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
    unsigned bank = DATA + descriptor_bank;
    switch (op) {
    case 0:
        ri_write(bank, addr, (mounted ? 19 : 0) | (motor ? 8 : 0) |
                 (at_end() ? 32 : 0) | (motor && !at_end() ? 64 : 0));
        return 0;
    case 3: motor = 0; return 0;
    }
    if (!mounted) return 11;
    if (op == 2 || op == 5) return 13;
    if (op == 1) { motor = 1; return 0; }
    if (op != 4) return 1;
    if (!motor) return 12;
    if (at_end()) return 14;
    ri_write(bank, addr, ri_read(TAPE + tape_bank, tape_pos));
    if (++tape_pos == CELLS) { ++tape_bank; tape_pos = 0; }
    return 0;
}

static unsigned mailbox(unsigned cmd) {
    unsigned bank = DATA + descriptor_bank;
    if (descriptor_bank >= 4 || descriptor_off > CELLS-4) return 2;
    if (ri_read(bank, descriptor_off) != 1 || ri_read(bank, descriptor_off+1) != 4) return 2;
    if (cmd == 0x400) return cassette(descriptor_off+3, ri_read(bank, descriptor_off+2));
    if (cmd != 10) return 1;
    /* HOST_IDLE has no nested pointers. Translate its descriptor before yielding. */
    ri_write(0,27,bank);
    ri_write(0,28,descriptor_off);
    ri_write(0,29,10);
    return ri_read(0,30);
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
    int rc;
    if (argc > 2) { puts("Usage: RIPPLE1 [cassette.RIT]"); return 1; }
    if (argc == 2) {
        rc = mount_record(argv[1]);
        if (rc) { say("RIPPLE1: "); say(argv[1]); say(": "); puts(ros_file_error(rc)); return 1; }
        say("Mounted "); say(argv[1]); puts(" (read-only). G 0:4 loads the next record.");
    }
    puts("rOS keys: Ctrl-C or F5 stops visitor code. F6 or RESET restarts; Q returns to DOS.");
    ri_clear();
    maps();
    ri_install();
    ri_enter();
    return 0;
}

/* r points to the complete guest register file on the private IRQ stack.
 * Words 32..34 are fault cause, bank and offset. Timer entry has cause zero. */
static void next_pc(unsigned *r) {
    if (++r[PC] == CELLS) { r[PC]=0; ++r[PCB]; }
}

static void suspend(unsigned *r, unsigned why, unsigned bank, unsigned pc) {
    unsigned i;
    for (i=0; i<REGS; ++i) ri_write(DATA+3,FRAME+i,r[i]);
    ri_write(DATA+3,FRAME+32,pc); ri_write(DATA+3,FRAME+33,bank);
    visiting=0; stepping=0; reason=why; motor=0;
    for (i=0; i<REGS; ++i) r[i]=0;
    r[PC]=1; /* firmware stop vector */
}

static void resume(unsigned *r, unsigned step) {
    unsigned i;
    for (i=0; i<REGS; ++i) r[i]=ri_read(DATA+3,FRAME+i);
    visiting=1; stepping=step; reason=0;
}

static void warm_reset(unsigned *r) {
    unsigned i;
    ri_install();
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
    case 11: return reason;
    case 27: return descriptor_bank;
    case 28: return descriptor_off;
    case 30: return status;
    case 31: return 1;
    }
    return ri_read(DATA,addr);
}

static void device_write(unsigned addr, unsigned value) {
    switch (addr) {
    case 0: ri_write(0,0,value); break;
    case 5: ri_write(0,5,value); break;
    case 6:
        if (value>1) fault="display mode is unavailable";
        break;
    case 17: case 18: case 19: case 20: fault="raw disk is unavailable"; break;
    case 21: if (value) fault="guest interrupts are unavailable"; break;
    case 27: descriptor_bank=value; break;
    case 28: descriptor_off=value; break;
    case 29: status=mailbox(value); break;
    }
    ri_write(DATA,addr,value);
}

unsigned ri_handle(unsigned *r) {
    unsigned op[4], bank=r[PCB], pc=r[PC], addr=r[34], value, was_step=stepping, was_running=visiting;
    if (!r[32]) {
        if (stepping) suspend(r,3,bank,pc);
        else if (visiting) poll_key(1);
    } else if (bank>=2 || pc>=CELLS) fault="guest instruction address is out of range";
    else {
        ri_fetch(CODE+bank,pc,op);
        if ((r[32]==2 || r[32]==3) && !r[33] && addr<512 && op[1]<32) {
            if (r[32]==2) r[op[1]]=device_read(addr);
            else if (addr!=11) device_write(addr,r[op[1]]);
            else {
                value=r[op[1]];
                if (value==3 || value==6) {
                    if (reason) { resume(r,value==6); return stepping ? ONE_STEP : RUNNING; }
                } else if (value==4) { warm_reset(r); return NEXT; }
                else if (value==5) return EXIT_GUEST;
                else if (value==1) { visiting=1; reason=0; }
                else if (value==2) { visiting=0; reason=0; }
            }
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
            case 0x24:
                if (op[2]!=5 && op[2]!=6) fault="guest control register is unavailable";
                break;
            default: fault="unsupported privileged instruction";
            }
            next_pc(r);
        } else fault="unmapped address or unsupported instruction";
        if (fault) {
            fault_pc=pc; fault_bank=bank; fault_cause=r[32];
            fault_space=r[33]; fault_address=addr;
            return EXIT_GUEST;
        }
        if (was_step) suspend(r,3,r[PCB],r[PC]);
        else if (was_running && visiting && !(r[32]==2 && (addr==2 || addr==3))) poll_key(1);
    }
    if (reset_requested) {
        reset_requested=0; stop_requested=0;
        warm_reset(r);
    } else if (stop_requested) {
        stop_requested=0;
        if (visiting) suspend(r,1,r[PCB],r[PC]);
    }
    r[0]=0;
    return visiting ? RUNNING : NEXT;
}

/* Called after switching the physical CPU and interrupt vector back to DOS. */
int ri_result(void) {
    if (!fault) return 0;
    say("RIPPLE1: "); say(fault); say(" at I "); hex4(fault_bank); putchar(58); hex4(fault_pc);
    say(" (trap "); hex4(fault_cause); say(", address "); hex4(fault_space); putchar(58);
    hex4(fault_address); puts(").");
    return 1;
}
