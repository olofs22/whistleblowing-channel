// Create an unassigned demo handler in the local Compose project.
// Only the digest enters the SQL command. Do not echo the invitation.
import { execFileSync } from 'node:child_process';
import { createHash, randomUUID } from 'node:crypto';
import { createInterface } from 'node:readline/promises';
import { Writable } from 'node:stream';

const prompt = createInterface({
  input: process.stdin,
  output: new Writable({ write(_chunk, _encoding, done) { done(); } }),
  terminal: Boolean(process.stdin.isTTY),
  historySize: 0,
});
if (process.stdin.isTTY) process.stderr.write('Paste a random 64-character hexadecimal invitation (hidden): ');
const invitation = await prompt.question('');
prompt.close();
if (process.stdin.isTTY) process.stderr.write('\n');
if (!/^[0-9a-fA-F]{64}$/.test(invitation)) throw new Error('Expected 64 hexadecimal characters.');

const digest = createHash('sha256').update(invitation).digest('hex');
const account = randomUUID();
execFileSync('docker', ['compose', 'exec', '-T', 'db', 'psql', '-q', '-U', 'whistleblowing', '-v', 'ON_ERROR_STOP=1'], {
  cwd: new URL('../', import.meta.url),
  input: `BEGIN;
    INSERT INTO staff_accounts (id, role) VALUES ('${account}', 'handler');
    INSERT INTO staff_invitations (account_id, token_hash, expires_at)
    VALUES ('${account}', decode('${digest}', 'hex'), now() + interval '10 minutes');
    COMMIT;`,
});
console.log('Staff account ID:', account);
console.log('The invitation expires in 10 minutes. No cases are assigned.');
