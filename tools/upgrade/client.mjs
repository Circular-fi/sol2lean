// anchor-vault upgraded in place on a cluster, under one Anchor client that stays open
// (scripts/upgrade-cluster.sh). The same scenario, for three users: on the original alone, across the
// upgrade, on the port alone. What the cluster does, and what the client makes of an error, must be the
// same for the three.
//
//   node client.mjs <rpc url> <dir with program.json, authority.json, original.so, port.so> <idl.json> <old.so> <out.json>
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";

const require = createRequire(`${process.env.S2L_CLIENT}/`);
const anchor = require("@coral-xyz/anchor");
const { Connection, Keypair, PublicKey, SystemProgram, Transaction, TransactionInstruction } = anchor.web3;
const [url, dir, idlPath, oldElf, out] = process.argv.slice(2);
const key = (f) => Keypair.fromSecretKey(Uint8Array.from(JSON.parse(readFileSync(`${dir}/${f}`))));
const [authority, programId] = [key("authority.json"), key("program.json").publicKey];
const TOKEN = new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
const ATA = new PublicKey("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const local = url.startsWith("http://127.0.0.1");
// a public RPC: at most four requests a second, and again when it closes the connection
let turn = Promise.resolve();
async function patient(...request) {
  for (let left = 5; ; left--) {
    await (turn = turn.then(() => sleep(250)));
    try { return await fetch(...request); } catch (e) { if (!left) throw e; }
  }
}
const connection = new Connection(url, { commitment: "confirmed", ...(local ? {} : { fetch: patient }) });
const idl = { ...JSON.parse(readFileSync(idlPath)), address: programId.toBase58() };
const programFor = (user) => new anchor.Program(idl, new anchor.AnchorProvider(connection, new anchor.Wallet(user), { commitment: "confirmed" }));

const pda = (seeds, id) => PublicKey.findProgramAddressSync(seeds, id)[0];
const ataOf = (owner) => pda([owner.toBuffer(), TOKEN.toBuffer(), mint.toBuffer()], ATA);
const vaultOf = (owner) => pda([Buffer.from("vault"), mint.toBuffer(), owner.toBuffer()], programId);
const u64 = (n) => { const b = Buffer.alloc(8); b.writeBigUInt64LE(BigInt(n)); return b; };
const meta = (pubkey, isWritable, isSigner = false) => ({ pubkey, isWritable, isSigner });
const send = (ixs, signers) => anchor.web3.sendAndConfirmTransaction(connection, new Transaction().add(...ixs), signers, { commitment: "confirmed" });

// --- a mint, and users with tokens
const mintKey = Keypair.generate();
const mint = mintKey.publicKey;
async function createMint() {
  const lamports = await connection.getMinimumBalanceForRentExemption(82);
  await send([
    SystemProgram.createAccount({ fromPubkey: authority.publicKey, newAccountPubkey: mint, lamports, space: 82, programId: TOKEN }),
    new TransactionInstruction({ programId: TOKEN, keys: [meta(mint, true)], data: Buffer.concat([Buffer.from([20, 6]), authority.publicKey.toBuffer(), Buffer.from([0])]) }),
  ], [authority, mintKey]);
}
async function newUser() {
  const user = Keypair.generate();
  const k = user.publicKey;
  await send([
    SystemProgram.transfer({ fromPubkey: authority.publicKey, toPubkey: k, lamports: 20_000_000 }),
    new TransactionInstruction({ programId: ATA, keys: [meta(authority.publicKey, true, true), meta(ataOf(k), true), meta(k, false), meta(mint, false), meta(SystemProgram.programId, false), meta(TOKEN, false)], data: Buffer.from([1]) }),
    new TransactionInstruction({ programId: TOKEN, keys: [meta(mint, true), meta(ataOf(k), true), meta(authority.publicKey, false, true)], data: Buffer.concat([Buffer.from([7]), u64(5_000_000)]) }),
  ], [authority]);
  return { user, program: programFor(user), records: [] };
}

// --- the scenario: calls that succeed, and one per kind of error
const move = (name, amount, change = {}) => (u, other) => {
  const o = u.user.publicKey;
  const accounts = { owner: o, mint, vault: vaultOf(o), vaultTokens: ataOf(vaultOf(o)), ownerTokens: ataOf(o), tokenProgram: TOKEN };
  for (const [k, f] of Object.entries(change)) accounts[k] = f(u, other);
  return u.program.methods[name](new anchor.BN(amount)).accountsStrict(accounts);
};
const initialize = (u) => {
  const o = u.user.publicKey;
  return u.program.methods.initialize().accountsStrict({ owner: o, mint, vault: vaultOf(o), vaultTokens: ataOf(vaultOf(o)), tokenProgram: TOKEN, associatedTokenProgram: ATA, systemProgram: SystemProgram.programId });
};
const STEPS = [
  ["deposit before initialize", move("deposit", 1)],
  ["initialize", initialize],
  ["initialize again", initialize],
  ["deposit 1500000", move("deposit", 1_500_000)],
  ["withdraw 400000", move("withdraw", 400_000)],
  ["withdraw too much", move("withdraw", 2_000_000)],
  ["deposit more than held", move("deposit", 9_000_000)],
  ["another user's vault", move("withdraw", 1, { vault: (u, other) => vaultOf(other.user.publicKey) })],
  ["another user's tokens", move("deposit", 1, { ownerTokens: (u, other) => ataOf(other.user.publicKey) })],
  ["the mint as the vault", move("deposit", 1, { vault: () => mint })],
  ["deposit 250000", move("deposit", 250_000)],
  ["withdraw everything", move("withdraw", 1_350_000)],
];
const HALF = 5;

// what a client reads of an error: its class, and the fields it tests
function read(e) {
  const a = e.error?.errorCode;
  const seen = { class: e.constructor.name, name: a?.code ?? null, number: a?.number ?? e.code ?? null };
  const raw = /custom program error: 0x([0-9a-f]+)/.exec(e.transactionError?.message ?? "");
  return { code: raw ? parseInt(raw[1], 16) : seen.number, seen };
}
async function run(u, other, from, to) {
  const o = u.user.publicKey;
  for (const [name, call] of STEPS.slice(from, to)) {
    const r = { step: name };
    try {
      const signature = await call(u, other).rpc();
      const tx = await connection.getTransaction(signature, { commitment: "confirmed", maxSupportedTransactionVersion: 0 });
      r.events = [...new anchor.EventParser(programId, u.program.coder).parseLogs(tx.meta.logMessages)].map((e) => ({ name: e.name, amount: e.data.amount.toString(), deposited: e.data.deposited.toString(), vault: e.data.vault.equals(vaultOf(o)) }));
      r.cu = tx.meta.computeUnitsConsumed;
    } catch (e) {
      const { code, seen } = read(e);
      if (code === null) throw e; // not an error of the program
      Object.assign(r, { code, seen });
    }
    const v = await u.program.account.vault.fetchNullable(vaultOf(o));
    r.vault = v && { owner: v.owner.equals(o), mint: v.mint.equals(mint), deposited: v.deposited.toString() };
    r.tokens = (await connection.getTokenAccountBalance(ataOf(o))).value.amount;
    u.records.push(r);
  }
}

// --- the upgrades, with Solana's own command line
const solana = (...args) => execFileSync("solana", ["-C", `${dir}/cli.yml`, ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
// a public RPC takes too few transactions for the 200 writes of an ELF: there they go to the leaders
const sending = local ? ["--use-rpc"] : ["--max-sign-attempts", "30"];
async function deploy(elf, what) {
  solana("program", "deploy", elf, "--program-id", `${dir}/program.json`, "--upgrade-authority", `${dir}/authority.json`, ...sending);
  const slot = await connection.getSlot("confirmed");
  while ((await connection.getSlot("confirmed")) < slot + 2) await sleep(300);
  console.log(`deployed: ${what}`);
}

const old = readFileSync(oldElf);
if (old[48] >= 3) throw new Error(`${oldElf} is SBPF v${old[48]}: give an older one`);
await deploy(`${dir}/original.so`, "the original (Anchor, SBPF v3)");
await createMint();
const [before, across, after, other] = [await newUser(), await newUser(), await newUser(), await newUser()];
await run(other, before, 0, 2); // a vault that is not theirs
const heard = [];
const listener = before.program.addEventListener("moved", (e) => heard.push(`${e.vault.toBase58()} ${e.amount} ${e.deposited}`));

await run(before, other, 0, STEPS.length);
await run(across, other, 0, HALF);
await deploy(`${dir}/port.so`, "the port (Lean), over the original");
await run(across, other, HALF, STEPS.length);
await run(after, other, 0, STEPS.length);

let refused = null;
try { await deploy(oldElf, `the original as SBPF v${old[48]}`); } catch (e) { refused = String(e.stderr || e.message).trim().split("\n").pop(); }
solana("program", "close", "--buffers"); // the rent of what was refused
console.log(`the original as SBPF v${old[48]}: ${refused ? `refused (${refused})` : "ACCEPTED"}`);

await deploy(`${dir}/original.so`, "the original (SBPF v3), over the port");
const back = [];
for (const u of [across, after]) {
  const n = u.records.length;
  await run(u, other, 3, 6);
  back.push(u.records.splice(n));
}
await sleep(1500);
await before.program.removeEventListener(listener);

// --- the comparison: everything but compute units
const plain = (r) => JSON.stringify({ ...r, cu: undefined });
let differs = 0;
for (const [who, u] of [["across the upgrade", across], ["on the port", after]]) {
  u.records.forEach((r, i) => {
    const was = before.records[i];
    if (plain(r) !== plain(was)) { differs++; console.log(`DIFFERS ${who}, ${r.step}:\n  original ${plain(was)}\n  here     ${plain(r)}`); }
  });
}
if (JSON.stringify(back[0].map(plain)) !== JSON.stringify(back[1].map(plain))) { differs++; console.log("DIFFERS back on the original"); }
const events = [before, across, after].flatMap((u) => u.records).concat(...back).flatMap((r) => r.events ?? []).length;
const show = (r) => (r.seen ? `${r.code}: ${r.seen.class} ${r.seen.name ?? ""}` : `ok, ${r.cu} CU`);
console.log(`\n${"step".padEnd(28)}${"original".padEnd(48)}port`);
before.records.forEach((r, i) => console.log(r.step.padEnd(28) + show(r).padEnd(48) + show(after.records[i])));
console.log(`\n${differs} difference(s) in results, errors as the client reads them, accounts, balances and events; the listener heard ${heard.length} of ${events} events`);
writeFileSync(out, JSON.stringify({ version: await connection.getVersion(), program: programId.toBase58(), refused, differs, heard: heard.length, events, before: before.records, across: across.records, after: after.records, back }, null, 1));
process.exit(differs || !refused || heard.length !== events ? 1 : 0);
