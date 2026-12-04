//! `Sol2Lean.U256` from Lean: `Ports.U256Probe` runs one operation per transaction (an operation
//! byte, then its operands) and emits the result, which must equal `num-bigint`'s. The operands are
//! edge values, random values of every word count, and divisions built so that Knuth's estimate
//! `q̂` is one too large and the step must add the divisor back. The checked `u128` forms, the `i64`
//! divisions and `abs` are compared with Rust's own `u128` and `i64`, errors and panics included.
//! Build the probe first:
//!   (cd ports && lake build Ports.U256Probe &&
//!    lake exe lean-svm build Ports.U256Probe Ports.U256Probe.entrypoint -o ../programs/elf/probe/u256.so)
use {
    base64::Engine,
    litesvm::LiteSVM,
    num_bigint::BigUint,
    solana_address::Address,
    solana_instruction::Instruction,
    solana_keypair::Keypair,
    solana_signer::Signer,
    solana_transaction::Transaction,
    std::collections::BTreeMap,
};

/// xorshift64*: deterministic, no dependency.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// A word, often an edge value.
    fn word(&mut self) -> u64 {
        match self.next() % 8 {
            0 => 0,
            1 => u64::MAX,
            2 => 1 << (self.next() % 64),
            3 => u64::MAX >> (self.next() % 64),
            4 => u64::MAX << (self.next() % 64),
            _ => self.next(),
        }
    }
    /// A value with exactly `words` significant words.
    /// A value of `base + [0, span)` significant words.
    fn value_in(&mut self, base: usize, span: u64) -> BigUint {
        let w = base + (self.next() % span) as usize;
        self.value(w)
    }
    fn value(&mut self, words: usize) -> BigUint {
        let mut w = [0u64; 4];
        for x in w.iter_mut().take(words) {
            *x = self.word();
        }
        if words > 0 && w[words - 1] == 0 {
            w[words - 1] = 1 + self.next() % u64::MAX;
        }
        from_words(&w)
    }
}

fn from_words(w: &[u64]) -> BigUint {
    BigUint::from_bytes_le(&w.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

/// `x` as `n` little-endian bytes (it must fit).
fn le(x: &BigUint, n: usize) -> Vec<u8> {
    let mut b = x.to_bytes_le();
    assert!(b.len() <= n, "{x} does not fit in {n} bytes");
    b.resize(n, 0);
    b
}

struct Probe {
    svm: LiteSVM,
    pid: Address,
    payer: Keypair,
    cus: BTreeMap<u8, Vec<u64>>,
    runs: usize,
}

impl Probe {
    fn new() -> Self {
        let elf = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../programs/elf/probe/u256.so")).expect("build the probe first");
        let mut svm = LiteSVM::new();
        let pid = Address::new_unique();
        svm.add_program(pid, &elf).unwrap();
        let payer = Keypair::new();
        svm.airdrop(&payer.pubkey(), 1_000_000_000_000).unwrap();
        Probe { svm, pid, payer, cus: BTreeMap::new(), runs: 0 }
    }
    /// Runs `op` on `operands`: the emitted bytes, or `None` when the transaction fails.
    fn run(&mut self, op: u8, operands: &[u8]) -> Option<Vec<u8>> {
        self.try_run(op, operands).ok()
    }
    /// Runs `op` on `operands`: the emitted bytes, or the transaction's error.
    fn try_run(&mut self, op: u8, operands: &[u8]) -> Result<Vec<u8>, String> {
        let mut data = vec![op];
        data.extend_from_slice(operands);
        let ix = Instruction { program_id: self.pid, accounts: vec![], data };
        let tx = Transaction::new_signed_with_payer(&[ix], Some(&self.payer.pubkey()), &[&self.payer], self.svm.latest_blockhash());
        let res = self.svm.send_transaction(tx);
        self.svm.expire_blockhash();
        self.runs += 1;
        let meta = res.map_err(|e| format!("{:?}", e.err))?;
        self.cus.entry(op).or_default().push(meta.compute_units_consumed);
        let line = meta.logs.iter().find_map(|l| l.strip_prefix("Program data: ")).expect("no event");
        Ok(base64::engine::general_purpose::STANDARD.decode(line).unwrap())
    }
    fn print_cus(&mut self) {
        for (op, cus) in self.cus.iter_mut() {
            cus.sort_unstable();
            println!("  {:12} CU median {:5}, max {:5} ({} runs)", NAMES[*op as usize], cus[cus.len() / 2], cus[cus.len() - 1], cus.len());
        }
    }
}

/// What `*Or` fails with in the probe (`aerr 6001`), and a panic.
const ERR: &str = "InstructionError(0, Custom(6001))";
const PANIC: &str = "InstructionError(0, ProgramFailedToComplete)";

const NAMES: [&str; 26] = [
    "mul128x128", "div256", "divRem128", "u256Shl", "u256Shr", "u256Add", "u256Sub", "u256Lt", "u256Words", "mulDiv128", "add128Or", "sub128Or",
    "mul128Or", "div128Or", "add128Chk", "sub128Chk", "mul128Chk", "div128Chk", "divChkI64", "remChkI64", "divOrI64", "remOrI64", "divEuclidI64",
    "remEuclidI64", "absChkI64", "absOrI64",
];

fn two256() -> BigUint {
    BigUint::from(1u8) << 256
}

fn check_div256(p: &mut Probe, n: &BigUint, d: &BigUint) {
    let mut a = le(n, 32);
    a.extend(le(d, 32));
    let got = p.run(1, &a).unwrap_or_else(|| panic!("div256 failed: {n:#x} / {d:#x}"));
    let mut want = le(&(n / d), 32);
    want.extend(le(&(n % d), 32));
    assert_eq!(got, want, "div256 {n:#x} / {d:#x}");
}

/// Divisions whose step `j` (the window of the normalized dividend aligned on `j`) gets a `q̂`
/// one too large: the window is `q̂ · v` with the divisor's low word dropped, plus less than
/// `q̂ · v[0]`. Both are then shifted right by `s` so that normalization rebuilds them.
fn addback_cases(rng: &mut Rng, count: usize) -> Vec<(BigUint, BigUint)> {
    let mut out = vec![];
    while out.len() < count {
        let k = 3 + (rng.next() % 2) as usize; // Knuth's correction sees the top two divisor words
        let s = [0u32, 1, 7, 31, 62, 63][(rng.next() % 6) as usize];
        let mut v = [0u64; 4];
        for x in v.iter_mut().take(k) {
            *x = rng.next();
        }
        v[k - 1] |= 1 << 63;
        v[0] |= 1 << 63; // a large low word: q̂ · v[0] is large
        if s > 0 {
            v[0] &= !((1u64 << s) - 1);
        }
        let vn = from_words(&v[..k]);
        let qhat = if k == 4 { 2 + rng.next() % ((1u64 << s.max(2)) - 2) } else { 2 + rng.next() % (u64::MAX - 2) };
        let mut top = v;
        top[0] = 0;
        let t = BigUint::from(qhat) * from_words(&top[..k]);
        let slack = BigUint::from(qhat) * BigUint::from(v[0]);
        let small = BigUint::from(rng.next()) % &slack;
        let window = t + small;
        let sh = (rng.next() % 2) as usize * 64;
        let low = if sh > 0 { BigUint::from(rng.next()) } else { BigUint::from(0u8) };
        let mut n_norm = (window << sh) + low;
        if s > 0 {
            n_norm = (n_norm >> s) << s;
        }
        if n_norm >= two256() << s {
            continue;
        }
        out.push((n_norm >> s, vn >> s));
    }
    out
}

#[test]
fn u256_matches_num_bigint() {
    let mut p = Probe::new();
    let mut rng = Rng(0x5EED_0001_2345_6789);
    let edges128: Vec<BigUint> = [0u128, 1, 2, u64::MAX as u128, 1 << 64, (1 << 64) + 1, u128::MAX, u128::MAX - 1, 1 << 127, (1 << 127) - 1]
        .iter()
        .map(|&x| BigUint::from(x))
        .collect();

    // 0 mul128x128
    let mut pairs: Vec<(BigUint, BigUint)> = edges128.iter().flat_map(|a| edges128.iter().map(move |b| (a.clone(), b.clone()))).collect();
    for _ in 0..2000 {
        let (wa, wb) = ((rng.next() % 3) as usize, (rng.next() % 3) as usize);
        pairs.push((rng.value(wa), rng.value(wb)));
    }
    for (a, b) in &pairs {
        let mut d = le(a, 16);
        d.extend(le(b, 16));
        assert_eq!(p.run(0, &d).expect("mul128x128 failed"), le(&(a * b), 32), "mul128x128 {a:#x} * {b:#x}");
    }

    // 1 div256: every pair of word counts, edge relations, add-back steps, zero divisor
    let max = two256() - 1u8;
    for nw in 0..=4 {
        for dw in 1..=4 {
            for _ in 0..250 {
                let (n, d) = (rng.value(nw), rng.value(dw));
                check_div256(&mut p, &n, &d);
            }
        }
    }
    for dw in 1..=4 {
        for _ in 0..50 {
            let d = rng.value(dw);
            for n in [d.clone(), &d - 1u8, &d + 1u8, &d * 2u8, &d * 2u8 - 1u8, max.clone()] {
                if n <= max {
                    check_div256(&mut p, &n, &d);
                }
            }
            check_div256(&mut p, &(&max - &max % &d - 1u8), &d);
        }
    }
    check_div256(&mut p, &max, &BigUint::from(1u8));
    check_div256(&mut p, &max, &max);
    // the 4-word case where Whirlpools' old `div` panics (docs/blind/REPORT-3.md, Limits)
    check_div256(&mut p, &((BigUint::from(1u8) << 255) + (BigUint::from(1u8) << 254)), &((BigUint::from(1u8) << 190) + (BigUint::from(1u8) << 63) - 1u8));
    let addback = addback_cases(&mut rng, 3000);
    for (n, d) in &addback {
        check_div256(&mut p, n, d);
    }
    let mut z = le(&rng.value(3), 32);
    z.extend([0u8; 32]);
    assert!(p.run(1, &z).is_none(), "div256 by zero must fail");

    // 2 divRem128
    let mut pairs: Vec<(BigUint, BigUint)> = edges128.iter().flat_map(|a| edges128.iter().map(move |b| (a.clone(), b.clone()))).collect();
    for _ in 0..3000 {
        let (wa, wb) = ((rng.next() % 3) as usize, 1 + (rng.next() % 2) as usize);
        pairs.push((rng.value(wa), rng.value(wb)));
    }
    for (n, d) in &pairs {
        let mut a = le(n, 16);
        a.extend(le(d, 16));
        if *d == BigUint::from(0u8) {
            assert!(p.run(2, &a).is_none(), "divRem128 by zero must fail");
            continue;
        }
        let mut want = le(&(n / d), 16);
        want.extend(le(&(n % d), 16));
        assert_eq!(p.run(2, &a).expect("divRem128 failed"), want, "divRem128 {n:#x} / {d:#x}");
    }

    // 3, 4 shifts
    let shifts = [0u64, 1, 31, 63, 64, 65, 127, 128, 129, 191, 192, 193, 255, 256, 257, 1000, u64::MAX];
    for i in 0..1500 {
        let x = rng.value_in(1, 4);
        let s = if i < shifts.len() * 20 { shifts[i % shifts.len()] } else { rng.next() % 300 };
        let mut a = le(&x, 32);
        a.extend(s.to_le_bytes());
        let (l, r) = if s >= 256 { (BigUint::from(0u8), BigUint::from(0u8)) } else { ((&x << s) % two256(), &x >> s) };
        assert_eq!(p.run(3, &a).expect("u256Shl failed"), le(&l, 32), "u256Shl {x:#x} << {s}");
        assert_eq!(p.run(4, &a).expect("u256Shr failed"), le(&r, 32), "u256Shr {x:#x} >> {s}");
    }

    // 5, 6 add / sub, 7 lt, 8 words
    for i in 0..1500 {
        let a = rng.value_in(0, 5);
        let b = match i % 4 {
            0 => a.clone(),
            1 => &max - &a,
            2 => (&a ^ BigUint::from(1u8 << (rng.next() % 8))) % two256(),
            _ => rng.value_in(0, 5),
        };
        let mut ab = le(&a, 32);
        ab.extend(le(&b, 32));
        let sum = &a + &b;
        let mut want = le(&(&sum % two256()), 32);
        want.extend(u64::from(sum >= two256()).to_le_bytes());
        assert_eq!(p.run(5, &ab).expect("u256Add failed"), want, "u256Add {a:#x} + {b:#x}");
        let diff = (&a + two256() - &b) % two256();
        let mut want = le(&diff, 32);
        want.extend(((a < b) as u64).to_le_bytes());
        assert_eq!(p.run(6, &ab).expect("u256Sub failed"), want, "u256Sub {a:#x} - {b:#x}");
        assert_eq!(p.run(7, &ab).expect("u256Lt failed"), ((a < b) as u64).to_le_bytes().to_vec(), "u256Lt {a:#x} < {b:#x}");
        let words = a.bits().div_ceil(64);
        assert_eq!(p.run(8, &ab[..32]).expect("u256Words failed"), words.to_le_bytes().to_vec(), "u256Words {a:#x}");
    }

    // 9 mulDiv128
    for _ in 0..1500 {
        let (x, y) = (rng.word(), rng.word());
        let d = rng.value_in(1, 2);
        let mut a = x.to_le_bytes().to_vec();
        a.extend(y.to_le_bytes());
        a.extend(le(&d, 16));
        let want = BigUint::from(x) * BigUint::from(y) / &d;
        assert_eq!(p.run(9, &a).expect("mulDiv128 failed"), le(&want, 16), "mulDiv128 {x:#x} * {y:#x} / {d:#x}");
    }

    println!("{} transactions, {} add-back divisions", p.runs, addback.len());
    p.print_cus();
}

/// The checked `u128` forms in memory (`Sol2Lean.U128`, `Sol2Lean.U256`), the `i64` divisions and
/// `abs` (`Sol2Lean.Num`) against Rust's own `u128` and `i64`: the value, else the error (`*Or`: the
/// chosen one; `*Chk` and the operators: a panic).
#[test]
fn checked_u128_and_i64_division_match_rust() {
    let mut p = Probe::new();
    let mut rng = Rng(0x5EED_0002_0000_0001);
    let edges: Vec<u128> =
        vec![0, 1, 2, 3, u64::MAX as u128, 1 << 64, (1 << 64) + 1, u128::MAX, u128::MAX - 1, 1 << 127, (1 << 127) - 1, u128::MAX / 3, 1 << 100];
    let mut pairs: Vec<(u128, u128)> = edges.iter().flat_map(|&a| edges.iter().map(move |&b| (a, b))).collect();
    let value = |r: &mut Rng| -> u128 {
        match r.next() % 3 {
            0 => r.word() as u128,
            1 => ((r.word() as u128) << 64) | r.word() as u128,
            _ => (((r.word() as u128) << 64) | r.word() as u128) >> (r.next() % 128),
        }
    };
    for _ in 0..1500 {
        let a = value(&mut rng);
        let b = value(&mut rng);
        pairs.push((a, b));
        // products and sums at the edge of 128 bits
        if a > 1 {
            let q = u128::MAX / a;
            pairs.extend([(a, q), (a, q + 1), (a, u128::MAX - a), (a, u128::MAX - a + 1)]);
        }
    }
    type Op = fn(u128, u128) -> Option<u128>;
    let ops: [(u8, u8, Op); 4] = [(10, 14, u128::checked_add), (11, 15, u128::checked_sub), (12, 16, u128::checked_mul), (13, 17, u128::checked_div)];
    for &(a, b) in &pairs {
        let mut d = a.to_le_bytes().to_vec();
        d.extend(b.to_le_bytes());
        for (or, chk, f) in ops {
            let (want_or, want_chk) = match f(a, b) {
                Some(v) => (Ok(v.to_le_bytes().to_vec()), Ok(v.to_le_bytes().to_vec())),
                None => (Err(ERR.to_string()), Err(PANIC.to_string())),
            };
            assert_eq!(p.try_run(or, &d), want_or, "{} {a:#x} {b:#x}", NAMES[or as usize]);
            assert_eq!(p.try_run(chk, &d), want_chk, "{} {a:#x} {b:#x}", NAMES[chk as usize]);
        }
    }

    let edges64: Vec<i64> = vec![0, 1, -1, 2, -2, 3, -3, 7, -7, 10, -10, i64::MIN, i64::MIN + 1, i64::MAX, i64::MAX - 1, 1 << 32, -(1 << 32)];
    let mut pairs64: Vec<(i64, i64)> = edges64.iter().flat_map(|&a| edges64.iter().map(move |&b| (a, b))).collect();
    for _ in 0..3000 {
        let a = rng.word() as i64;
        let b = match rng.next() % 3 {
            0 => rng.word() as i64,
            1 => (rng.next() % 200) as i64 - 100,
            _ => (rng.word() as i64) >> (rng.next() % 64),
        };
        pairs64.push((a, b));
    }
    type Op64 = fn(i64, i64) -> Option<i64>;
    // op, Rust, what `None` is in the port
    let ops64: [(u8, Op64, &str); 6] = [
        (18, i64::checked_div, PANIC),
        (19, i64::checked_rem, PANIC),
        (20, i64::checked_div, ERR),
        (21, i64::checked_rem, ERR),
        (22, i64::checked_div_euclid, PANIC),
        (23, i64::checked_rem_euclid, PANIC),
    ];
    for &(a, b) in &pairs64 {
        let mut d = a.to_le_bytes().to_vec();
        d.extend(b.to_le_bytes());
        for (op, f, none) in ops64 {
            let want = f(a, b).map(|v| v.to_le_bytes().to_vec()).ok_or(none.to_string());
            assert_eq!(p.try_run(op, &d), want, "{} {a} {b}", NAMES[op as usize]);
        }
    }
    // `abs` (`overflow-checks`: a panic on `i64::MIN`) and `checked_abs`, on every dividend
    let dividends = edges64.iter().copied().chain(pairs64[edges64.len() * edges64.len()..].iter().map(|&(a, _)| a));
    for a in dividends {
        let d = a.to_le_bytes();
        for (op, none) in [(24u8, PANIC), (25, ERR)] {
            let want = a.checked_abs().map(|v| v.to_le_bytes().to_vec()).ok_or(none.to_string());
            assert_eq!(p.try_run(op, &d), want, "{} {a}", NAMES[op as usize]);
        }
    }
    println!("{} transactions", p.runs);
    p.print_cus();
}
