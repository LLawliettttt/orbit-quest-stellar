// Deploy OrbitQuest to Stellar testnet and run a full quest lifecycle:
// create (escrow 5 XLM) -> claim -> approve (payout). Prints contract ID
// and transaction hashes only; secrets are read from local stellar-cli
// identity files and never printed.
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { homedir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  rpc, TransactionBuilder, Networks, Operation, Keypair, Address,
  nativeToScVal, Contract, hash, scValToNative,
} from '@stellar/stellar-sdk';

const RPC_URL = 'https://soroban-testnet.stellar.org';
const NATIVE_SAC = 'CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC';
const server = new rpc.Server(RPC_URL);

function loadKey(alias) {
  // Ask stellar-cli for the secret over a pipe; it is never printed.
  const secret = execFileSync(
    join(homedir(), 'workspace/tools/stellar/stellar'),
    ['keys', 'secret', alias], { encoding: 'utf8' }).trim();
  return Keypair.fromSecret(secret);
}

async function send(keypair, operation) {
  const account = await server.getAccount(keypair.publicKey());
  const tx = new TransactionBuilder(account, {
    fee: '1000000',
    networkPassphrase: Networks.TESTNET,
  }).addOperation(operation).setTimeout(120).build();
  const prepared = await server.prepareTransaction(tx);
  prepared.sign(keypair);
  const sent = await server.sendTransaction(prepared);
  if (sent.status === 'ERROR') {
    throw new Error(`send failed: ${JSON.stringify(sent.errorResult)}`);
  }
  let result = await server.getTransaction(sent.hash);
  while (result.status === 'NOT_FOUND') {
    await new Promise((r) => setTimeout(r, 2000));
    result = await server.getTransaction(sent.hash);
  }
  if (result.status !== 'SUCCESS') {
    throw new Error(`tx ${sent.hash} status ${result.status}`);
  }
  return { hash: sent.hash, returnValue: result.returnValue };
}

const poster = loadKey('orbit-poster');
const hunter = loadKey('orbit-hunter');
console.log('poster', poster.publicKey());
console.log('hunter', hunter.publicKey());

const here = dirname(fileURLToPath(import.meta.url));
const wasm = readFileSync(join(here, '../target/wasm32v1-none/release/orbit_quest.wasm'));

const upload = await send(poster, Operation.uploadContractWasm({ wasm }));
const wasmHash = scValToNative(upload.returnValue);
console.log('upload tx', upload.hash);
console.log('wasm hash', wasmHash.toString('hex'));

const salt = hash(Buffer.from('orbit-quest-v1'));
const create = await send(poster, Operation.createCustomContract({
  address: new Address(poster.publicKey()),
  wasmHash,
  salt,
}));
const contractId = Address.fromScVal(create.returnValue).toString();
console.log('deploy tx', create.hash);
console.log('contract id', contractId);

const contract = new Contract(contractId);

const init = await send(poster, contract.call('init', new Address(NATIVE_SAC).toScVal()));
console.log('init tx', init.hash);

const deadline = BigInt(Math.floor(Date.now() / 1000) + 7 * 24 * 3600);
const created = await send(poster, contract.call(
  'create_quest',
  new Address(poster.publicKey()).toScVal(),
  nativeToScVal('Design the OrbitQuest logo', { type: 'string' }),
  nativeToScVal(50_000_000n, { type: 'i128' }),
  nativeToScVal(deadline, { type: 'u64' }),
));
const questId = scValToNative(created.returnValue);
console.log('create_quest tx', created.hash, 'quest id', questId.toString());

const claimed = await send(hunter, contract.call(
  'claim',
  nativeToScVal(questId, { type: 'u64' }),
  new Address(hunter.publicKey()).toScVal(),
));
console.log('claim tx', claimed.hash);

const approved = await send(poster, contract.call(
  'approve', nativeToScVal(questId, { type: 'u64' })));
console.log('approve tx', approved.hash);

// Read-only verification via simulation.
async function read(fn, ...args) {
  const account = await server.getAccount(poster.publicKey());
  const tx = new TransactionBuilder(account, {
    fee: '100', networkPassphrase: Networks.TESTNET,
  }).addOperation(contract.call(fn, ...args)).setTimeout(60).build();
  const sim = await server.simulateTransaction(tx);
  return scValToNative(sim.result.retval);
}

const quest = await read('get_quest', nativeToScVal(questId, { type: 'u64' }));
console.log('quest', JSON.stringify(quest, (k, v) =>
  typeof v === 'bigint' ? v.toString() : v));
const stats = await read('stats_of', new Address(hunter.publicKey()).toScVal());
console.log('hunter stats', JSON.stringify(stats, (k, v) =>
  typeof v === 'bigint' ? v.toString() : v));
console.log('quest_count', (await read('quest_count')).toString());
