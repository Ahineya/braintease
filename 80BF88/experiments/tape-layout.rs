//! Offline experiments on the 690-cell 80BF88. Build with rustc -O --edition 2021.
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const HEADER: usize = 70;
const LANES: usize = 31;
const CELLS: usize = HEADER + 20 * LANES;
const USAGE: &str = "usage:\n  tape-layout edges IMAGE.bf WEIGHTS\n  tape-layout emit direct|lane-major|static|guided|mapped INPUT.bf OUTPUT.bf [WEIGHTS_OR_MAP]\n  tape-layout trace IMAGE.bf WEIGHTS [BIOS.bin]\ntrace writes bus bytes to stdout. Supply BF replies on stdin or run the IBM reset prefix using the BIOS.";

#[derive(Default, Clone, Copy)]
struct Travel {
    delta: i32,
    min: i32,
    max: i32,
    count: u64,
}
impl Travel {
    fn push(&mut self, d: i32) -> Result<()> {
        self.delta = self
            .delta
            .checked_add(d)
            .ok_or("pointer displacement overflow")?;
        self.min = self.min.min(self.delta);
        self.max = self.max.max(self.delta);
        self.count += 1;
        Ok(())
    }
    fn end(self, p: usize) -> Result<usize> {
        let p = p as i64;
        if p + i64::from(self.min) < 0 || p + i64::from(self.max) >= CELLS as i64 {
            return Err("pointer excursion outside the 80BF88 core".into());
        }
        Ok((p + i64::from(self.delta)) as usize)
    }
}
struct Step {
    travel: Travel,
    op: u8,
    jump: usize,
}
struct Image {
    steps: Vec<Step>,
    tail: Travel,
}
impl Image {
    fn parse(source: &[u8]) -> Result<Self> {
        let mut steps: Vec<Step> = vec![];
        let mut stack = vec![];
        let mut travel = Travel::default();
        for &c in source {
            match c {
                b'<' => travel.push(-1)?,
                b'>' => travel.push(1)?,
                c if c.is_ascii_whitespace() => (),
                b'+' | b'-' | b',' | b'.' | b'[' | b']' => {
                    let at = steps.len();
                    let mut jump = 0;
                    if c == b'[' {
                        stack.push(at);
                    }
                    if c == b']' {
                        let start = stack.pop().ok_or("unmatched ]")?;
                        steps[start].jump = at + 1;
                        jump = start + 1;
                    }
                    steps.push(Step {
                        travel,
                        op: c,
                        jump,
                    });
                    travel = Travel::default();
                }
                _ => return Err(format!("unexpected byte 0x{c:02x} in expanded image").into()),
            }
        }
        if !stack.is_empty() {
            return Err("unmatched [".into());
        }
        Ok(Self {
            steps,
            tail: travel,
        })
    }
    /// A static location is valid on both edges of a bracket only if each
    /// loop can skip, repeat and exit with its pointer at the same cell.
    fn stationary(&self, mut visit: impl FnMut(usize, usize, Option<u8>)) -> Result<()> {
        let mut p = 0;
        let mut stack = vec![];
        for s in &self.steps {
            let next = s.travel.end(p)?;
            if s.op == b'[' {
                stack.push(next);
            }
            if s.op == b']' && stack.pop() != Some(next) {
                return Err("layout requires a stationary pointer across each loop".into());
            }
            visit(p, next, Some(s.op));
            p = next;
        }
        let end = self.tail.end(p)?;
        visit(p, end, None);
        if end != 0 {
            return Err("CPU must return to the tape origin".into());
        }
        Ok(())
    }
}

struct Weights(Vec<Vec<i64>>);
impl Weights {
    fn new() -> Self {
        Self(vec![vec![0; CELLS]; CELLS])
    }
    fn visit(&mut self, a: usize, b: usize) {
        if a != b {
            self.0[a.min(b)][a.max(b)] += 1;
        }
    }
    fn save(&self, path: &str) -> Result<()> {
        let mut text = String::new();
        for (a, row) in self.0.iter().enumerate() {
            for (b, n) in row.iter().enumerate() {
                if *n != 0 {
                    writeln!(text, "{a} {b} {n}")?;
                }
            }
        }
        fs::write(path, text)?;
        Ok(())
    }
    fn read(path: &str) -> Result<Self> {
        let mut result = Self::new();
        for line in fs::read_to_string(path)?.lines() {
            let nums = line
                .split_whitespace()
                .map(str::parse::<usize>)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let &[a, b, n] = nums.as_slice() else {
                return Err("expected two cells and an edge weight".into());
            };
            if a >= b || b >= CELLS || n == 0 || result.0[a][b] != 0 {
                return Err("invalid or duplicate weighted edge".into());
            }
            result.0[a][b] = i64::try_from(n)?;
        }
        // Subsequent weighted distances and their signed differences fit in i64.
        let total: i128 = result.0.iter().flatten().map(|&n| i128::from(n)).sum();
        if total * (CELLS as i128) > i128::from(i64::MAX) {
            return Err("edge weights too large".into());
        }
        Ok(result)
    }
    fn fit(&self, guided: bool) -> Vec<usize> {
        let mut adjacent = vec![vec![]; CELLS];
        for (a, row) in self.0.iter().enumerate() {
            for (b, &w) in row.iter().enumerate() {
                if w > 0 {
                    adjacent[a].push((b, w));
                    adjacent[b].push((a, w));
                }
            }
        }
        let free: Vec<_> = (0..CELLS)
            .filter(|&i| {
                if i < HEADER {
                    // Pin the machine interface, register queue and four-cell wire scratch.
                    return guided && !matches!(i,0..=7|11|18..=20|23|24|28|33|40|49..=52);
                }
                let lane = (i - HEADER) % LANES;
                let row = (i - HEADER) / LANES;
                // The halving idiom uses four equally spaced cells. The machine
                // and capture harness inspect the sixteen architectural bit rows.
                !(5..=8).contains(&lane)
                    && (row >= 16 || !matches!(lane,0..=3|12|13|16..=19|21..=24))
            })
            .collect();
        let cost = |pos: &[usize]| -> i64 {
            adjacent
                .iter()
                .enumerate()
                .map(|(a, edges)| {
                    edges
                        .iter()
                        .filter(|&&(b, _)| b > a)
                        .map(|&(b, w)| w * pos[a].abs_diff(pos[b]) as i64)
                        .sum::<i64>()
                })
                .sum()
        };
        // Relax the permutation independently at each fixed cell. Its heaviest
        // movable neighbors get the closest distinct free slots. Two movable
        // endpoints must remain at least one cell apart.
        let mut bound = 0;
        let mut movable = [false; CELLS];
        for &a in &free {
            movable[a] = true;
        }
        for (a, edges) in adjacent.iter().enumerate() {
            let mut weights = Vec::new();
            for &(b, w) in edges {
                match (movable[a], movable[b]) {
                    (false, false) if a < b => bound += w * a.abs_diff(b) as i64,
                    (true, true) if a < b => bound += w,
                    (false, true) => weights.push(w),
                    _ => (),
                }
            }
            if !weights.is_empty() {
                let mut distances: Vec<_> = free.iter().map(|&b| a.abs_diff(b)).collect();
                distances.sort_unstable();
                weights.sort_unstable_by(|a, b| b.cmp(a));
                bound += weights
                    .iter()
                    .zip(distances)
                    .map(|(w, d)| w * d as i64)
                    .sum::<i64>();
            }
        }
        let mut pos: Vec<_> = (0..CELLS).collect();
        let initial = cost(&pos);
        loop {
            let mut best = (0, 0, 0);
            for (i, &a) in free.iter().enumerate() {
                for &b in &free[i + 1..] {
                    // The edge between the swapped cells retains its length.
                    let gain = |a: usize, b: usize| {
                        adjacent[a]
                            .iter()
                            .filter(|&&(k, _)| k != b)
                            .map(|&(k, w)| {
                                w * (pos[a].abs_diff(pos[k]) as i64
                                    - pos[b].abs_diff(pos[k]) as i64)
                            })
                            .sum::<i64>()
                    };
                    let improvement = gain(a, b) + gain(b, a);
                    if improvement > best.0 {
                        best = (improvement, a, b);
                    }
                }
            }
            if best.0 == 0 {
                break;
            }
            pos.swap(best.1, best.2);
        }
        eprintln!(
            "training graph: {initial} direct moves, {} after placement, lower bound {bound}",
            cost(&pos)
        );
        pos
    }
}

fn read_map(path: &str) -> Result<Vec<usize>> {
    let mut pos = vec![usize::MAX; CELLS];
    let mut used = [false; CELLS];
    for line in fs::read_to_string(path)?.lines() {
        let (a, b) = line
            .split_once(' ')
            .ok_or("expected logical and physical index")?;
        let (a, b) = (a.parse::<usize>()?, b.trim().parse::<usize>()?);
        if a >= CELLS || b >= CELLS || pos[a] != usize::MAX || used[b] {
            return Err("layout must be a permutation of the core".into());
        }
        pos[a] = b;
        used[b] = true;
    }
    if pos[0] != 0 || !used.iter().all(|v| *v) {
        return Err("provide a complete map with the origin at zero".into());
    }
    Ok(pos)
}

fn emit(mode: &str, image: &Image, output: &str, training: Option<&String>) -> Result<()> {
    let mut weights = Weights::new();
    image.stationary(|a, b, _| weights.visit(a, b))?;
    if training.is_some() != matches!(mode, "guided" | "mapped") {
        return Err("guided needs a weights file and mapped needs a placement file".into());
    }
    let pos: Vec<_> = match mode {
        "direct" => (0..CELLS).collect(),
        "lane-major" => (0..CELLS)
            .map(|i| {
                if i < HEADER {
                    i
                } else {
                    HEADER + (i - HEADER) % LANES * 20 + (i - HEADER) / LANES
                }
            })
            .collect(),
        "static" => weights.fit(false),
        "mapped" => read_map(training.unwrap())?,
        "guided" => Weights::read(training.unwrap())?.fit(true),
        _ => return Err(USAGE.into()),
    };
    let mut out = Vec::new();
    let mut moves = 0u64;
    image.stationary(|a, b, op| {
        let n = pos[a].abs_diff(pos[b]);
        moves += n as u64;
        out.resize(out.len() + n, if pos[a] > pos[b] { b'<' } else { b'>' });
        if let Some(op) = op {
            out.push(op);
        }
    })?;
    if matches!(mode, "guided" | "static" | "lane-major") {
        let mut map = String::new();
        for (a, b) in pos.iter().enumerate() {
            writeln!(map, "{a} {b}")?;
        }
        fs::write(format!("{output}.map"), map)?;
    }
    fs::write(output, out)?;
    eprintln!("{moves} pointer commands in {output}");
    Ok(())
}

struct ResetBus {
    mem: Vec<u8>,
    frame: Vec<u8>,
    reply: Option<u8>,
    ack: bool,
}
impl ResetBus {
    fn new(rom: Vec<u8>) -> Result<Self> {
        if rom.len() != 8192 {
            return Err("expected the 8 KiB IBM 5150 U33 BIOS".into());
        }
        let mut mem = vec![0; 1 << 20];
        mem[0xfe000..].copy_from_slice(&rom);
        Ok(Self {
            mem,
            frame: vec![],
            reply: None,
            ack: false,
        })
    }
    fn input(&mut self) -> Result<u8> {
        if self.ack {
            self.ack = false;
            return Ok(0);
        }
        self.reply
            .take()
            .ok_or_else(|| "no motherboard reply pending".into())
    }
    fn output(&mut self, byte: u8) -> Result<bool> {
        if self.reply.is_some() || self.ack {
            return Err("incomplete previous reply".into());
        }
        self.frame.push(byte);
        let length = match self.frame[0] {
            0 => 4,
            1 => 5,
            3 => 8,
            _ => return Err("unexpected device request in CPU POST prefix".into()),
        };
        if self.frame.len() < length {
            return Ok(false);
        }
        let mut done = false;
        match self.frame[0] {
            0 | 1 => {
                let address =
                    u32::from_be_bytes([0, self.frame[1], self.frame[2], self.frame[3]]) as usize;
                let cell = self.mem.get_mut(address).ok_or("nonphysical address")?;
                if self.frame[0] == 0 {
                    self.reply = Some(*cell);
                    done = address == 0xfe0b0;
                } else {
                    *cell = self.frame[4];
                }
            }
            3 => {
                self.ack = true;
                self.reply = Some(0);
            }
            _ => unreachable!(),
        }
        self.frame.clear();
        Ok(done)
    }
}

fn trace(image: &Image, weight_path: &str, bios: Option<&String>) -> Result<()> {
    let mut board = bios
        .map(fs::read)
        .transpose()?
        .map(ResetBus::new)
        .transpose()?;
    let mut replies = vec![];
    if board.is_none() {
        io::stdin().read_to_end(&mut replies)?;
    }
    let mut replies = replies.into_iter();
    let mut tape = [0u16; CELLS];
    let (mut pc, mut p) = (0, 0);
    let mut distance = 0u64;
    let mut weights = Weights::new();
    let mut output = io::BufWriter::new(io::stdout().lock());
    let mut endpoint = false;
    while let Some(s) = image.steps.get(pc) {
        let to = s.travel.end(p)?;
        weights.visit(p, to);
        distance += s.travel.count;
        p = to;
        match s.op {
            b'+' => tape[p] = tape[p].wrapping_add(1),
            b'-' => tape[p] = tape[p].wrapping_sub(1),
            b'[' if tape[p] == 0 => {
                pc = s.jump;
                continue;
            }
            b']' if tape[p] != 0 => {
                pc = s.jump;
                continue;
            }
            b'[' if s.jump == pc + 3
                && image.steps[pc + 1].op == b'-'
                && image.steps[pc + 1].travel.count == 0
                && image.steps[pc + 2].travel.count == 0 =>
            {
                tape[p] = 0;
                pc = s.jump;
                continue; // [-] contributes no pointer travel.
            }
            b'[' | b']' => (),
            b'.' => {
                let byte = tape[p] as u8;
                output.write_all(&[byte])?;
                if let Some(board) = &mut board {
                    if board.output(byte)? {
                        endpoint = true;
                        break;
                    }
                }
            }
            b',' => {
                tape[p] = u16::from(match &mut board {
                    Some(board) => board.input()?,
                    None => replies.next().ok_or("reply stream exhausted")?,
                })
            }
            _ => unreachable!(),
        }
        pc += 1;
    }
    if !endpoint {
        let end = image.tail.end(p)?;
        weights.visit(p, end);
        distance += image.tail.count;
        if end != 0 || board.is_some() || replies.next().is_some() {
            return Err("incomplete replay".into());
        }
    }
    output.flush()?;
    weights.save(weight_path)?;
    eprintln!("{distance} executed pointer commands");
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, input, path] if cmd == "edges" => {
            let img = Image::parse(&fs::read(input)?)?;
            let mut weights = Weights::new();
            img.stationary(|a, b, _| weights.visit(a, b))?;
            weights.save(path)
        }
        [cmd, mode, input, output, rest @ ..] if cmd == "emit" && rest.len() <= 1 => {
            if Path::new(input) == Path::new(output) {
                return Err("use a separate output image".into());
            }
            emit(
                mode,
                &Image::parse(&fs::read(input)?)?,
                output,
                rest.first(),
            )
        }
        [cmd, input, path, rest @ ..] if cmd == "trace" && rest.len() <= 1 => {
            trace(&Image::parse(&fs::read(input)?)?, path, rest.first())
        }
        _ => Err(USAGE.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_all_bracket_edges_and_intermediate_excursions() {
        for body in ["[>]", "<>", "[<+>]", ">", ">["] {
            assert!(
                Image::parse(body.as_bytes())
                    .and_then(|p| p.stationary(|_, _, _| ()))
                    .is_err(),
                "{body}"
            );
        }
        let p = Image::parse(b">[->+<]<> <").unwrap();
        let mut edges = vec![];
        p.stationary(|a, b, op| edges.push((a, b, op))).unwrap();
        assert_eq!(edges.last(), Some(&(1, 0, None)));
    }

    #[test]
    fn a_swap_can_bring_a_private_cell_next_to_an_observed_register() {
        let mut graph = Weights::new();
        for _ in 0..8 {
            graph.visit(23, 36);
        }
        let pos = graph.fit(true);
        assert_eq!(pos[23].abs_diff(pos[36]), 1);
        for i in [0, 23, 24, 40, 70, 75, 76, 77, 78] {
            assert_eq!(pos[i], i);
        }
        let mut permutation = pos;
        permutation.sort_unstable();
        assert_eq!(permutation, (0..CELLS).collect::<Vec<_>>());
    }
}
