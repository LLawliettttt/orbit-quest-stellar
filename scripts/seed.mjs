// Seed extra open quests on the deployed OrbitQuest contract so judges
// see a live board, not just one paid quest.
import { execFileSync } from 'node:child_process';
import { homedir } from 'node:os';
import { join } from 'node:path';
import {
  rpc, TransactionBuilder, Networks, Keypair, Address, nativeToScVal,
  Contract, scValToNative,
} from '@stellar/stellar-sdk';

const CONTRACT_ID = 'CARA4RRY5H3H64Y66UNYUNYU4MLE2ISOGI3VHOH2DKPOD75VFKQWHIXK';
const server = new rpc.Server('https://soroban-testnet.stellar.org');
const poster = Keypair.fromSecret(execFileSync(
  join(homedir(), 'workspace/tools/stellar/stellar'),
  ['keys', 'secret', 'orbit-poster'], { encoding: 'utf8' }).trim());
const contract = new Contract(CONTRACT_ID);

async function send(operation) {
  const account = await server.getAccount(poster.publicKey());
  const tx = new TransactionBuilder(account, {
    fee: '1000000', networkPassphrase: Networks.TESTNET,
  }).addOperation(operation).setTimeout(120).build();
  const prepared = await server.prepareTransaction(tx);
  prepared.sign(poster);
  const sent = await server.sendTransaction(prepared);
  let result = await server.getTransaction(sent.hash);
  while (result.status === 'NOT_FOUND') {
    await new Promise((r) => setTimeout(r, 2000));
    result = await server.getTransaction(sent.hash);
  }
  if (result.status !== 'SUCCESS') throw new Error(sent.hash + ' ' + result.status);
  return { hash: sent.hash, returnValue: result.returnValue };
}

const deadline = BigInt(Math.floor(Date.now() / 1000) + 14 * 24 * 3600);
for (const [title, xlm] of [
  ['Translate the OrbitQuest README to Indonesian', 30_000_000n],
  ['Record a 60-second demo video', 80_000_000n],
  ['Audit the escrow cancel path', 120_000_000n],
]) {
  const r = await send(contract.call(
    'create_quest',
    new Address(poster.publicKey()).toScVal(),
    nativeToScVal(title, { type: 'string' }),
    nativeToScVal(xlm, { type: 'i128' }),
    nativeToScVal(deadline, { type: 'u64' }),
  ));
  console.log('quest', scValToNative(r.returnValue).toString(), title, 'tx', r.hash);
}
