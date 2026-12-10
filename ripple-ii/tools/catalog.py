"""Generate build dependencies and the guest's plain-text catalog from the same list."""
import csv
import re
import sys
from itertools import groupby
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXAMPLES = ROOT.parent / "c-test/examples"


def entries():
    with (ROOT / "apps/catalog.tsv").open() as src:
        rows = list(csv.DictReader(src, delimiter="\t"))
    names = [row["DOS"] for row in rows]
    if len(set(names)) != len(names) or any(not re.fullmatch(r"[A-Z0-9]{1,8}", n) for n in names):
        raise ValueError("Each application needs a unique DOS name of 1 to 8 uppercase letters or digits")
    return rows


FOLDERS = {"Console": "CONSOLE", "Languages": "LANG", "TEXT40": "TEXT40",
           "RGB565": "RGB565", "Network": "NETWORK"}


def configuration(rows):
    folders = dict.fromkeys(FOLDERS[row["Group"]] for row in rows)
    print("[shell]")
    print("path=" + ";".join("\\APPS\\" + folder for folder in folders))


def makefile(rows):
    print("PROGRAMS :=", " ".join(row["DOS"] + ".RXE" for row in rows))
    disk_files = [f'$(BUILD)/{r["DOS"]}.RXE:APPS/{FOLDERS[r["Group"]]}/{r["DOS"]}.RXE' for r in rows]
    print("APP_FILES :=", " ".join(disk_files))
    for row in rows:
        name, source, group = row["DOS"], row["Source"], row["Group"]
        if source.endswith(".ASM"):
            continue  # Built by the guest assembler and linker.
        # Local editions take precedence. Other examples build from the archive.
        local = ROOT / "apps" / (source + ".c")
        prefix = "apps" if local.is_file() else "examples"
        obj = f"$(BUILD)/{prefix}/{source}.pobj"
        extras = ""
        if name == "FORTHDSK":
            extras = " $(addprefix $(BUILD)/ros/,disk.pobj fat16.pobj newfile.pobj)"
        print(f"$(BUILD)/{name}.RXE: {obj}{extras}")
        print(f"$(BUILD)/{prefix}/{source}.asm: $(BUILD)/catalog.mk")
        flags = {"TEXT40": "-D display_flush=ros_text_frame",
                 "RGB565": "-D graphics_flush=ros_rgb_frame",
                 "Network": "-D vm_next_tick=ros_app_tick"}
        if group in flags:
            print(f"$(BUILD)/{prefix}/{source}.asm: APP_FLAGS := {flags[group]}")


def catalog(rows):
    print("Ripple II application collection")
    print("At C:\\>, type the name at the left to launch a program.")
    print("Escape returns from graphics and network programs to DOS.")
    for group, programs in groupby(rows, lambda row: row["Group"]):
        print(f"\n{group}   C:\\APPS\\{FOLDERS[group]}")
        for row in programs:
            print(f'  {row["DOS"]:<9} {row["What to try"]}')


if __name__ == "__main__":
    {"make": makefile, "text": catalog, "ini": configuration}[sys.argv[1]](entries())
