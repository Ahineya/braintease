#!/usr/bin/env node
// Create a deterministic FAT16 disk image with files and directories.
import fs from 'node:fs';
import { createHash } from 'node:crypto';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {backupImage, pruneImageBackups} from '../../ports/fuzix/tools/image-backup.mjs';

const BPS = 512;
const SPC = 4;
const RESERVED = 1;
const NUM_FATS = 2;
const ROOT_ENT = 512;
const MEDIA = 0xf8;
const SECS_PER_FAT = 32;
const TOTAL_SECS = 32768; // 16 MiB

const workGeometry = {totalSectors: 65536, sectorsPerFat: 64}; // 32 MiB
// Upgrade out-of-date source only when the visitor still has the shipped bytes.
const oldSeedHashes = new Map([
  ['OBERON/COMPILER/OBEMIT.ASM', [
    '3fe48f7f70aad6d8fb9809cb9f269b54b241c3bd0e60bb47e7cb5365c5e4ed3e',
  ]],
  ['BASIC/NUMBERS.ASM', [
    '66a2b2ae9bee6ff74a9bc8effc68195c242e02ceb08a349fbf06ef3c5de0cf61',
  ]],
  ['BASIC/EVAL.ASM', [
    'a923c74cb595d53280554fb93ac633c8ebaaf795d27088368cc0da5010335021',
  ]],
  ['GAMES/FREIGHT/DOCK.ASM', [
    'da4aa19c27bd34f71e4b8975c50bb547ddae0d1fc2c6fdff492a7ae649c5632a',
    '6d19c9a876722059c3917f0248814b9055e62b13d10e02d7b1b462b8e0dfe443',
  ]],
  ['GAMES/FREIGHT/BLDSOKO.BAS', [
    '936217c197745bf9e41e9de854c89501ef78baf8271610fcef46fc73ec1e901d',
    '4841844daef6f9db1f4635d44e9b770751f4fa141d14d27061404c75761a7840',
  ]],
  ['GAMES/FREIGHT/SOKO.MOD', [
    '632976989b8d113cb1008a04e7f20bccaf8e2f258ba377ff25adb527294f6177',
    'c629cc7898cad30a878db345b909bc19697050d0cc142f3ac9703f99d64bab7a',
  ]],
  ['ADD42.ASM', [
    '00f88d04b9f1874f02e3d96a10375325330933211a0fa29e29e1e27f03780bee',
  ]],
  ['BASIC/FLOW.ASM', [
    '9ba31bc1b87989457421f84acc81fbd9fb6a0a6e7ca16930468dd3bf37cd84cb',
  ]],
  ['OBERON/COMPILER/OBLEX.ASM', [
    'e2b18541c032787d2bde0fdaeee1b2da1b5ecd831f2b72649d035f33947f8452',
    '2b2fc0975f63373505bccb630b5c2961445ac6cd6a5bb9a3c96afd1342cb751e',
    'c50856873e10b29e2db21de3d0616664a25a0f66fc627be7f4cd2549e316a3b5',
  ]],
  ['OBERON/COMPILER/OBPARSE.ASM', [
    '9336bf553483d87fb3a1def6be9f6d0c938b3ea6c57ffcd5a19f4e200c76b1f4',
    'a1aebf4924b2ec40cdc4418c5180efcd92e14d95f6b14718953a6e1e085a8ef0',
    '37d998c06b48caa1825acda38898cb038ee5e52460d5e0d7f4d0f3c9d6286185',
    'e36539343cd260fa8dc87f89474ba629d127faf7183a040c00170558383ce7d5',
  ]],
  ['OBERON/COMPILER/BUILDOB.BAS', [
    '8415a8dc71dba45ac8acfcbc5d86f7fe9b5558a5ecce291caae66702a14a133e',
    '7e77fb5d7e8f4dcc905fa9217d8a6f00ccef9c0bf78c4f04525d6f81ec506f92',
    '99ee48fda1d20999acd93739b92fd2dfa39eb10fa2d363d8edd1b8e17a64cffc',
  ]],
  ['OBERON/CONSOLE.ASM', [
    'cf7b9b873cc8d2df84a2ff3cd85c6029614d04ce10df740e247e2444035fc1ba',
  ]],
  ['OBERON/COMPILER/OBFLOW.ASM', [
    '6bd65cf6382f1592927008abf3654f4d2b2764bb8fa2fdf305743bd732e6fc2d',
    '48f7c2a30d45a0dce337243226ecaa25df4a14d42141adc581675c4dd4da3820',
  ]],
]);

function canon83(name) {
  const upper = name.toUpperCase();
  const extension = path.extname(upper);
  const base = extension ? upper.slice(0, -extension.length) : upper;
  const result = base.slice(0, 8).padEnd(8) + extension.slice(1, 4).padEnd(3);
  if (!/^[\x20-\x7e]{11}$/.test(result)) {
    throw new Error(`FAT filename must contain ASCII characters: ${name}`);
  }
  return result;
}

export function fat16Image(files, {totalSectors = TOTAL_SECS, sectorsPerFat = SECS_PER_FAT,
                                    sectorsPerCluster = SPC, imageFactory = size => Buffer.alloc(size)} = {}) {
  const rootSecs = Math.ceil(ROOT_ENT * 32 / BPS);
  const fatOffset = RESERVED * BPS;
  const rootOffset = (RESERVED + NUM_FATS * sectorsPerFat) * BPS;
  const dataOffset = rootOffset + rootSecs * BPS;
  const clusterBytes = sectorsPerCluster * BPS;
  const clusterCount = Math.floor((totalSectors * BPS - dataOffset) / clusterBytes);
  if (!Number.isInteger(totalSectors) || !Number.isInteger(sectorsPerFat)
      || totalSectors < 1 || totalSectors > 0xffffffff || sectorsPerFat < 1 || sectorsPerFat > 65535
      || !Number.isInteger(sectorsPerCluster) || sectorsPerCluster < 1 || sectorsPerCluster > 128
      || (sectorsPerCluster & (sectorsPerCluster - 1))
      || clusterCount < 4085 || clusterCount >= 0xffee
      || clusterCount + 2 > sectorsPerFat * BPS / 2) {
    throw new Error('Invalid FAT16 geometry');
  }
  if (files.filter(f => !/[\\/]/.test(f.name)).length > ROOT_ENT) throw new Error(`FAT root directory holds at most ${ROOT_ENT} files`);
  const requiredClusters = files.reduce((total, file) => total + Math.ceil(file.data.length / clusterBytes), 0);
  if (requiredClusters > clusterCount) throw new Error('Files exceed FAT16 image capacity');

  const image = imageFactory(totalSectors * BPS);
  image.set([0xeb, 0x3c, 0x90], 0);
  image.write('MSDOS5.0', 3, 'ascii');
  image.writeUInt16LE(BPS, 11);
  image.writeUInt8(sectorsPerCluster, 13);
  image.writeUInt16LE(RESERVED, 14);
  image.writeUInt8(NUM_FATS, 16);
  image.writeUInt16LE(ROOT_ENT, 17);
  image.writeUInt16LE(totalSectors <= 65535 ? totalSectors : 0, 19);
  image.writeUInt8(MEDIA, 21);
  image.writeUInt16LE(sectorsPerFat, 22);
  image.writeUInt16LE(32, 24);
  image.writeUInt16LE(2, 26);
  // Preserve the existing image layout, including its total-sector mirror.
  image.writeUInt32LE(totalSectors, 32);
  image.writeUInt8(0x80, 36);
  image.writeUInt8(0x29, 38);
  image.writeUInt32LE(0x12345678, 39);
  image.write('RIPPLEOS  ', 43, 'ascii');
  image.write('FAT16   ', 54, 'ascii');
  image.writeUInt16LE(0xaa55, 510);

  function fatSet(cluster, value) {
    for (let fat = 0; fat < NUM_FATS; ++fat) {
      image.writeUInt16LE(value, fatOffset + fat * sectorsPerFat * BPS + cluster * 2);
    }
  }
  fatSet(0, 0xff00 | MEDIA);
  fatSet(1, 0xffff);

  return files.length ? updateFat16Image(image, files) : image;
}

// Stage all changes on a copy before publishing the image.
export function updateFat16Image(source, files) {
  const image = Buffer.isBuffer(source) ? Buffer.from(source) : source.fork();
  if (image.length < 512 || image.readUInt16LE(510) !== 0xaa55) {
    throw new Error('Not a FAT16 disk image');
  }
  const bps = image.readUInt16LE(11);
  const spc = image.readUInt8(13);
  const reserved = image.readUInt16LE(14);
  const fats = image.readUInt8(16);
  const entries = image.readUInt16LE(17);
  const sectors = image.readUInt16LE(19) || image.readUInt32LE(32);
  const fatBytes = image.readUInt16LE(22) * bps;
  const fatStart = reserved * bps;
  const rootStart = fatStart + fats * fatBytes;
  const rootEnd = rootStart + entries * 32;
  const dataStart = rootStart + Math.ceil(entries * 32 / bps) * bps;
  const clusterBytes = bps * spc;
  const clusters = Math.floor((sectors * bps - dataStart) / clusterBytes);
  const clusterLimit = Math.min(clusters + 2, 0xfff0);
  if (![512, 1024, 2048, 4096].includes(bps) || !spc || (spc & (spc - 1))
      || !reserved || !fats || !entries || !fatBytes || sectors * bps > image.length
      || rootEnd > dataStart || dataStart > image.length || clusters < 4085
      || clusters >= 65525 || (clusters + 2) * 2 > fatBytes) {
    throw new Error('Unsupported or corrupt FAT16 layout');
  }
  const fat = image.subarray(fatStart, fatStart + fatBytes);
  for (let index = 1; index < fats; ++index) {
    if (!fat.equals(image.subarray(fatStart + index * fatBytes, fatStart + (index + 1) * fatBytes))) {
      throw new Error('FAT copies disagree; refusing to update');
    }
  }
  function fatSet(cluster, value) {
    fat.writeUInt16LE(value, cluster * 2);
    for (let index = 0; index < fats; ++index) {
      image.writeUInt16LE(value, fatStart + index * fatBytes + cluster * 2);
    }
  }
  const startOf = cluster => dataStart + (cluster - 2) * clusterBytes;
  function chain(first) {
    const seen = new Set();
    for (let c = first; c < 0xfff8; c = fat.readUInt16LE(c * 2)) {
      if (c < 2 || c >= clusterLimit || seen.has(c)) throw new Error('Invalid cluster chain');
      seen.add(c);
    }
    return [...seen];
  }
  let candidate = 2;
  function allocate() {
    while (candidate < clusterLimit && fat.readUInt16LE(candidate * 2)) ++candidate;
    if (candidate >= clusterLimit) throw new Error('Files exceed available FAT16 space');
    const c = candidate++;
    fatSet(c, 0xffff);
    image.fill(0, startOf(c), startOf(c) + clusterBytes);
    return c;
  }

  // The root has fixed slots; subdirectories use ordinary cluster chains.
  function findEntry(dir, name, create = false) {
    const dirChain = dir ? chain(dir) : [];
    const ranges = dir ? dirChain.map(c => [startOf(c), startOf(c) + clusterBytes])
                       : [[rootStart, rootEnd]];
    let free;
    scan: for (let i = 0; i < ranges.length; ++i) {
      const [start, end] = ranges[i];
      for (let pos = start; pos < end; pos += 32) {
        const first = image.readUInt8(pos);
        if (first === 0 || first === 0xe5) free ??= pos;
        if (!first) {
          const next = pos + 32 < end ? pos + 32 : ranges[i + 1]?.[0];
          if (create && free === pos && next !== undefined) image.writeUInt8(0, next);
          break scan;
        }
        if (first !== 0xe5 && image.subarray(pos, pos + 11).toString('ascii') === name) return pos;
      }
    }
    if (!create) return undefined;
    if (free === undefined) {
      if (!dir) throw new Error('FAT root directory is full');
      const c = allocate();
      fatSet(dirChain[dirChain.length - 1], c);
      free = startOf(c);
    }
    image.fill(0, free, free + 32);
    image.write(name, free, 'ascii');
    return free;
  }

  function subdirectory(parent, name) {
    const slot = findEntry(parent, name);
    if (slot !== undefined) {
      if ((image.readUInt8(slot + 11) & 0x18) !== 0x10) throw new Error('Expected a directory: ' + name);
      const first = image.readUInt16LE(slot + 26);
      if (first < 2 || first >= clusterLimit) throw new Error('Invalid directory cluster');
      return first;
    }
    const entry = findEntry(parent, name, true);
    const c = allocate();
    for (const [pos, label, first] of [[entry, name, c], [startOf(c), '.'.padEnd(11), c],
                                        [startOf(c) + 32, '..'.padEnd(11), parent]]) {
      image.write(label, pos, 'ascii');
      image.writeUInt8(0x10, pos + 11);
      image.writeUInt16LE(first, pos + 26);
    }
    return c;
  }

  function fileChain(slot) {
    const first = image.readUInt16LE(slot + 26);
    const blocks = first ? chain(first) : [];
    if (blocks.length * clusterBytes < image.readUInt32LE(slot + 28)) throw new Error('Short cluster chain');
    return blocks;
  }
  function identical(slot, blocks, data) {
    return image.readUInt32LE(slot + 28) === data.length && blocks.every((c, i) => {
      const part = data.subarray(i * clusterBytes, (i + 1) * clusterBytes);
      return image.subarray(startOf(c), startOf(c) + part.length).equals(part);
    });
  }

  // On old work disks each name in the shipped catalog was a managed root
  // executable. Only relocate those names, once, even across compiler versions.
  function rootText(name) {
    const slot = findEntry(0, canon83(name));
    if (slot === undefined || (image.readUInt8(slot + 11) & 0x18) ||
        image.readUInt32LE(slot + 28) > 16384) return '';
    const data = fileChain(slot).map(c => image.subarray(startOf(c), startOf(c) + clusterBytes));
    return Buffer.concat(data).toString('latin1', 0, image.readUInt32LE(slot + 28));
  }
  const legacy = new Set();
  if (files.some(f => f.migrateFromRoot)) {
    const catalog = rootText('APPS.TXT');
    if (catalog.startsWith('Ripple II application collection') && /^Console\r?$/m.test(catalog)) {
      for (const match of catalog.matchAll(/^  ([A-Z0-9]{1,8}) +\S/gm)) legacy.add(canon83(match[1] + '.RXE'));
    } else if (!catalog && rootText('README.TXT').startsWith('Welcome to Ripple II rOS!')) {
      for (const app of ['HELLO', 'BF', 'SIERP', 'FORTH']) legacy.add(canon83(app + '.RXE'));
    }
  }
  const names = new Set();
  const oldOberon = findEntry(0, canon83('OBERON'));
  function moveFromOberon(parent, name) {
    if (oldOberon === undefined || findEntry(parent, name) !== undefined) return;
    const dir = image.readUInt16LE(oldOberon + 26);
    const old = findEntry(dir, name);
    if (old === undefined || (image[old + 11] & 0x18)) return;
    const slot = findEntry(parent, name, true);
    image.copy(image, slot, old, old + 32);
    image[old] = 0xe5;
  }
  const released = new Set();
  const writes = [];
  for (const file of files) {
    const parts = file.name.split(/[\\/]/);
    if (parts.some(p => !p || p === '.' || p === '..')) throw new Error('Invalid destination: ' + file.name);
    const keys = parts.map(canon83);
    const path = keys.join('/');
    if (names.has(path)) throw new Error('Duplicate replacement: ' + file.name);
    names.add(path);
    const name = keys.pop();
    const parent = keys.reduce(subdirectory, 0);
    if (file.moveOberon) {
      moveFromOberon(parent, name);
      const [stem, ext] = parts.at(-1).toUpperCase().split('.');
      const products = ext === 'MOD' ? ['ASM','RPO','LST'] : ext === 'ASM' ? ['RPO','LST'] : [];
      if (stem === 'OBC' || stem === 'SOKO') products.push('RXE');
      for (const suffix of products) moveFromOberon(parent, canon83(stem + '.' + suffix));
    }
    const target = findEntry(parent, name);
    const slot = target ?? findEntry(parent, name, true);
    if (image.readUInt8(slot + 11) & 0x18) throw new Error('Expected a regular file: ' + file.name);
    if (target === undefined && parent && file.migrateFromRoot && legacy.has(name)) {
      const old = findEntry(0, name);
      if (old !== undefined && !(image.readUInt8(old + 11) & 0x18)) {
        image.set(image.subarray(old, old + 32), slot);
        image.writeUInt8(0xe5, old);
        if (identical(slot, fileChain(slot), file.data)) continue;
      }
    }
    const blocks = fileChain(slot);
    if (target !== undefined && file.seed) {
      const shippedHashes = oldSeedHashes.get(file.name.toUpperCase());
      if (!shippedHashes) continue;
      const hash = createHash('sha256');
      let remaining = image.readUInt32LE(slot + 28);
      for (const c of blocks) {
        const bytes = Math.min(clusterBytes, remaining);
        hash.update(image.subarray(startOf(c), startOf(c) + bytes));
        remaining -= bytes;
      }
      if (!shippedHashes.includes(hash.digest('hex'))) continue;
    }
    if (target !== undefined && identical(slot, blocks, file.data)) continue;
    for (const c of blocks) {
      if (released.has(c)) throw new Error('Shared file cluster chain');
      released.add(c);
    }
    writes.push({slot, data: file.data});
  }
  for (const cluster of released) fatSet(cluster, 0);
  candidate = 2;
  for (const {data, slot} of writes) {
    let first = 0, previous = 0;
    for (let offset = 0; offset < data.length; offset += clusterBytes) {
      const c = allocate();
      first ||= c;
      if (previous) fatSet(previous, c);
      image.set(data.subarray(offset, offset + clusterBytes), startOf(c));
      previous = c;
    }
    image.writeUInt8(image.readUInt8(slot + 11) | 0x20, slot + 11);
    image.writeUInt16LE(first, slot + 26);
    image.writeUInt32LE(data.length, slot + 28);
  }
  return image;
}

// Move the FAT copies and data area together. All directory cluster numbers survive.
export function extendWorkDisk(image) {
  const oldSectors = image.length / BPS;
  if (![20480, 32768].includes(oldSectors) || image.readUInt16LE(11) !== BPS ||
      image[13] !== SPC || image.readUInt16LE(14) !== RESERVED || image[16] !== NUM_FATS ||
      image.readUInt16LE(17) !== ROOT_ENT || image.readUInt16LE(19) !== oldSectors ||
      image.readUInt16LE(22) !== SECS_PER_FAT || image.readUInt32LE(32) !== oldSectors ||
      image.readUInt16LE(510) !== 0xaa55) return image;
  const {totalSectors, sectorsPerFat} = workGeometry;
  const grown = Buffer.alloc(totalSectors * BPS);
  const oldFat = SECS_PER_FAT * BPS, newFat = sectorsPerFat * BPS, start = RESERVED * BPS;
  image.copy(grown, 0, 0, start);
  for (let i = 0; i < NUM_FATS; i++)
    image.copy(grown, start + i * newFat, start + i * oldFat, start + (i + 1) * oldFat);
  image.copy(grown, start + NUM_FATS * newFat, start + NUM_FATS * oldFat);
  grown.writeUInt16LE(0, 19);
  grown.writeUInt16LE(sectorsPerFat, 22);
  grown.writeUInt32LE(totalSectors, 32);
  return grown;
}

// Track the distribution installed on this particular image. Guest writes keep
// its inode. Replacing the disk or losing the receipt triggers a full install.
function diskIdentity(output) {
  const stat = fs.statSync(output, {bigint: true});
  return stat.dev + ':' + stat.ino;
}

function bootPlan(output, files) {
  const receipt = output + '.installed.json';
  let previous = {};
  if (fs.existsSync(output) && fs.existsSync(receipt)) {
    try {
      const saved = JSON.parse(fs.readFileSync(receipt, 'utf8'));
      if (saved.disk === diskIdentity(output) && saved.files) previous = saved.files;
    } catch (e) {
      if (!(e instanceof SyntaxError)) throw e;
    }
  }
  const hashes = Object.fromEntries(files.map(file =>
    [file.name, createHash('sha256').update(file.data).digest('hex')]));
  return {
    changed: files.filter(file => previous[file.name] !== hashes[file.name]),
    record() {
      const temp = receipt + '.tmp-' + process.pid;
      try {
        fs.writeFileSync(temp, JSON.stringify({disk: diskIdentity(output), files: hashes}), {flag: 'wx'});
        fs.renameSync(temp, receipt);
      } finally {
        if (fs.existsSync(temp)) fs.unlinkSync(temp);
      }
    }
  };
}

function main(args) {
  let output;
  let update = false;
  let backup = false;
  let workDisk = false;
  let boot = false;
  const inputs = [];
  let positionalOnly = false;
  for (let i = 0; i < args.length; ++i) {
    const arg = args[i];
    if (!positionalOnly && arg === '--') {
      positionalOnly = true;
    } else if (!positionalOnly && (arg === '-h' || arg === '--help')) {
      console.log('Usage: node mkfat16.mjs [--update [--backup] [--work-disk [--boot]]] -o IMAGE [src:DESTNAME | src ...]');
      return;
    } else if (!positionalOnly && arg === '--work-disk') {
      workDisk = true;
    } else if (!positionalOnly && arg === '--boot') {
      boot = true;
    } else if (!positionalOnly && arg === '--update') {
      update = true;
    } else if (!positionalOnly && arg === '--backup') {
      backup = true;
    } else if (!positionalOnly && (arg === '-o' || arg === '--output')) {
      if (++i >= args.length) throw new Error(`${arg} requires a filename`);
      output = args[i];
    } else if (!positionalOnly && arg.startsWith('--output=')) {
      output = arg.slice('--output='.length);
    } else if (!positionalOnly && arg.startsWith('-')) {
      throw new Error(`Unknown option: ${arg}`);
    } else {
      inputs.push(arg);
    }
  }
  if (!output) throw new Error('An output image is required (-o IMAGE)');
  if (backup && !update) throw new Error('--backup requires --update');
  const files = inputs.map(input => {
    const separator = input.indexOf(':');
    const source = separator < 0 ? input : input.slice(0, separator);
    const name = separator < 0 ? path.basename(source) : input.slice(separator + 1);
    if (!fs.statSync(source).isFile()) throw new Error(`Not a file: ${source}`);
    return { name, data: fs.readFileSync(source),
             seed: workDisk && (['ROS.INI', 'ADD42.ASM', 'RIPPLE1.DSK'].includes(name.toUpperCase()) || /^BASIC\/[^/]+\.(ASM|BAS)$/i.test(name)
                               || /^(?:OBERON(?:\/(?:COMPILER|LIB))?|GAMES\/FREIGHT)\/[^/]+\.(ASM|MOD|BAS|SOK)$/i.test(name)),
             moveOberon: workDisk && /^(?:OBERON\/(?:COMPILER|LIB)|GAMES\/FREIGHT)\//i.test(name),
             migrateFromRoot: workDisk && /^APPS\/[^/]+\/[^/]+\.RXE$/i.test(name) };
  });
  if (boot && !(workDisk && update)) throw new Error('--boot requires --work-disk and --update');
  const plan = boot ? bootPlan(output, files) : undefined;
  const install = plan ? plan.changed : files;
  if (plan && !install.length) return;
  const existing = update && fs.existsSync(output) ? fs.readFileSync(output) : undefined;
  const image = existing ? updateFat16Image(workDisk ? extendWorkDisk(existing) : existing, install) : fat16Image(install, workDisk ? workGeometry : undefined);
  if (existing?.equals(image)) {
    if (plan) plan.record();
    console.log(`unchanged ${output}`);
    return;
  }
  fs.mkdirSync(path.dirname(path.resolve(output)), { recursive: true });
  if (existing && backup) {
    const saved = backupImage(output, existing);
    if (saved) console.log(`saved previous disk to ${saved}`);
  }
  const temporary = `${output}.tmp-${process.pid}`;
  const descriptor = fs.openSync(temporary, 'wx', existing ? fs.statSync(output).mode : 0o666);
  try {
    try {
      fs.writeFileSync(descriptor, image);
      fs.fsyncSync(descriptor);
    } finally {
      fs.closeSync(descriptor);
    }
    fs.renameSync(temporary, output);
  } finally {
    if (fs.existsSync(temporary)) fs.unlinkSync(temporary);
  }
  if (plan) plan.record();
  if (existing && backup) pruneImageBackups(output);
  console.log(`wrote ${output} files ${files.length}`);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    main(process.argv.slice(2));
  } catch (error) {
    console.error(`error: ${error.message}`);
    process.exitCode = 1;
  }
}
