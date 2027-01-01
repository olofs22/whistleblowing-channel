# Legal requirements

Read 2026-12-25. The statute was read at [lagen.nu/2021:890](https://lagen.nu/2021:890), an unofficial consolidation in Swedish,
because riksdagen.se was unavailable. The English wording below is our own paraphrase, not an official translation.
Check the official text before making any compliance claim.

## The Swedish Whistleblower Act (SFS 2021:890) → system requirements

| ID | Provision | Requirement | In the system |
|----|-----------|-------------|---------------|
| R1 | Ch. 5 § 2 | Channels are mandatory for employers with 50 or more employees | Target audience |
| R2 | Ch. 5 § 5 | Designated, independent and autonomous case handlers | Roles, case assignment |
| R3 | Ch. 5 § 7 | Also open to volunteers, trainees, contractors, board members, active shareholders and others | Reporters need no login |
| R4 | Ch. 5 § 8 | Written and oral reports, and a physical meeting on request | Form and meeting request |
| R5 | Ch. 5 § 8 | Acknowledge receipt within 7 days | Acknowledgement deadline |
| R6 | Ch. 5 § 8 | Give feedback within 3 months of the acknowledgement. If none was sent, and that was not due to the reporter, count from 7 days after receipt | Feedback deadline |
| R7 | Ch. 5 § 8 | Where relevant, tell the reporter before identifying information is disclosed | Warning step before disclosure |
| R8 | Ch. 5 § 9 | Provide information on internal and external reporting | Information page |
| R9 | Ch. 7 § 6 | Only designated people have access, limited to what they need | Per-case authorization |
| R10 | Ch. 7 § 7 | Do not collect clearly irrelevant personal data; delete it promptly | Redaction and deletion |
| R11 | Ch. 7 § 8, Ch. 8 § 4 | Retain for at most 2 years after the case is closed | Automatic retention job |
| R12 | Ch. 8 §§ 1–3 | Document oral reports; recording needs consent; the reporter may check, correct and sign | Oral report record flow |
| R13 | Ch. 9 § 1 | Duty of confidentiality about identities | Encryption, access log |

Notes:
- No acknowledgement is needed if the reporter declined it, or if it could be expected to reveal their identity (Ch. 5 § 8).
- If the acknowledgement is late, we still count the feedback deadline from 7 days after receipt. This is our design
  choice ([ADR 0012](../adr/0012-acknowledgement-and-feedback.md)).
- If the reporter declined the acknowledgement, we still count the feedback deadline from 7 days after receipt. This is our design choice.
- In the public sector, the Public Access to Information and Secrecy Act (2009:400) replaces Ch. 9 § 1.
  Version 1 therefore targets **private employers**.

## GDPR
- The Swedish data protection authority, IMY, considers that a
  [data protection impact assessment (DPIA) should be carried out](https://www.imy.se/vanliga-fragor-och-svar/behover-vi-gora-en-konsekvensbedomning-for-var-interna-rapporteringskanal/)
  for internal reporting channels.
- [IMY on whistleblowing and personal data](https://www.imy.se/verksamhet/dataskydd/dataskydd-pa-olika-omraden/arbetsliv/visselblasning/)
- The project should therefore include a DPIA template and a draft record of processing activities.

## To monitor
The European Commission is evaluating Directive (EU) 2019/1937
([background](https://whistleblowingmonitor.eu/eu-evaluation-of-whistleblowing-directive-now-underway/)).
We could not confirm whether the report has been published.

## Not checked
The text of the directive, the preparatory works (Prop. 2020/21:193), SFS 2021:949 and sector-specific rules.
