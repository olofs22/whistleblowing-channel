// Operator-only demo utility. Never select report content, identity or receipt codes.
import { execFileSync } from 'node:child_process';
import { createInterface } from 'node:readline/promises';

function query(input) {
  return execFileSync('docker', ['compose', 'exec', '-T', 'db', 'psql', '-Atq', '-U', 'whistleblowing', '-v', 'ON_ERROR_STOP=1'], {
    cwd: new URL('../', import.meta.url),
    input, encoding: 'utf8',
  }).trim();
}

const rows = query(`SELECT c.id, c.received_on FROM cases c
  WHERE NOT EXISTS (SELECT 1 FROM case_assignments x WHERE x.case_id=c.id)
  ORDER BY c.received_on, c.id;`);

if (!rows) {
  console.log('No unassigned cases.');
} else {
  console.log('Unassigned case ID | Received date');
  console.log(rows);
  const prompt = createInterface({input:process.stdin,output:process.stdout,historySize:0});
  try {
    const id = (await prompt.question('Case ID: ')).trim();
    const account = (await prompt.question('Staff account ID: ')).trim();
    const uuid = /^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/i;
    if (!uuid.test(id) || !uuid.test(account) || !rows.split('\n').some(row=>row.startsWith(id+'|'))) {
      throw new Error('Choose a listed case and enter a valid account ID.');
    }
    const result = query(`BEGIN;
      SELECT 1 FROM cases WHERE id='${id}' FOR UPDATE;
      INSERT INTO case_assignments(case_id,account_id)
      SELECT '${id}', a.id FROM staff_accounts a
      WHERE a.id='${account}' AND a.role='handler' AND a.enabled
        AND NOT EXISTS (SELECT 1 FROM case_assignments WHERE case_id='${id}')
      FOR SHARE OF a
      RETURNING 'assigned';
      COMMIT;`);
    if (!result.endsWith('assigned')) throw new Error('Check the handler and the current assignment.');
    console.log('Case assigned. Refresh the dashboard.');
  } finally {
    prompt.close();
  }
}
