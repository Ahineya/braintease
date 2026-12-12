"""Run the live CPU on a plain BF interpreter using a recorded motherboard reply stream."""
from pathlib import Path
import subprocess
import sys


def check(image, interpreter):
    # MOV AL,5A / MOV [1234],AL / MOV AL,0 / MOV AL,[1234] / OUT 80,AL.
    # Reserved FE /2 stops the CPU after the final prefetch.
    rom = bytes.fromhex('b0 5a a2 34 12 b0 00 a0 34 12 e6 80 fe d0')
    requests = bytearray()
    replies = bytearray()

    def read(address, byte):
        requests.extend(b'\x00' + address.to_bytes(3, 'big'))
        replies.append(byte)

    for i, opcode in enumerate(rom):
        read(0xffff0 + i, opcode)
        if i == 5:
            requests.extend(bytes.fromhex('01 00 12 34 5a'))
        if i == 10:
            read(0x1234, 0x5a)

        if i == 12:
            # OUT completes T3 at guest clock 69. The low port byte is first.
            requests.extend(bytes.fromhex('03 45 00 00 00 80 00 5a'))
            replies.extend((0, 0))
    result = subprocess.run([*interpreter, image], input=replies,
                            stdout=subprocess.PIPE, timeout=120, check=True)
    if result.stdout != requests:
        raise ValueError(f'wrong bus transcript: {result.stdout[:256].hex(" ")}')
    print('PASS: plain BF booted from a zero tape and exchanged RAM and port bytes over stdin/stdout')


if __name__ == '__main__':
    check(Path(sys.argv[1]), sys.argv[2:])
