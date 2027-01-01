# 0012 Acknowledgement and feedback are messages with a kind

Status: Accepted · 2027-01-01

## Context
The reporter must get an acknowledgement within 7 days and feedback within 3 months (R5 and R6 in the
[legal requirements](../research/01-legal-requirements.md)). Today the system only shows when they are due. A reply is an
ordinary message and does not show that either has been done.

Feedback means the measures taken and the reasons for them. Software cannot judge whether a text says that, so a case
handler has to decide.

## Decision
**Sending is the record.** A message from a case handler has a kind: message, acknowledgement or feedback. The
acknowledgement or feedback is the message that the reporter can read, and its date is the day it was sent. Nobody can
mark something as done without sending it, and the server sets the date.

**Rules**
- Only the assigned handler can send them, with the same access check as for a reply (ADR 0006).
- A case has at most one acknowledgement. The database enforces it, also for simultaneous requests.
- A case can have feedback several times. The first one meets the deadline, and all of them are shown.
- Feedback can be sent without an acknowledgement. The missing acknowledgement is still shown.
- They cannot be edited, withdrawn or given another kind. The handler confirms the kind before sending.

**Deadlines**
- The feedback deadline is 3 months from the acknowledgement, or from 7 days after receipt, whichever is **earlier**.
  The statute counts from the acknowledgement, without saying what a late one means. With our rule, acknowledging late
  never gives more time. This is our design choice, and stricter than the wording requires.
- A deadline is open, met, met late or overdue. The server decides, in the domain crate. The web client only displays it.
- The handler's list is sorted by the nearest open deadline.

**If the reporter does not want an acknowledgement**
There is no such choice in version 1. The statute allows leaving it out if the reporter declined it, or if it could
reveal who they are. Here it is only shown to someone who enters the receipt code, and nothing is sent to an address or
a phone. If none is sent, the feedback deadline counts from 7 days after receipt, as today.

**What people see**
- The reporter sees when the acknowledgement and feedback were given, or when they are due, and the kind of each message.
- The handler sees the same, and what is overdue. The acknowledgement starts from a text that can be edited.

**Storage**
- `messages` gets a `kind` column. Existing messages become ordinary messages.
- The kind is part of the associated data of the encrypted text, like the author, number and date
  ([ADR 0011](0011-bind-case-key-to-receipt-code.md)). A changed kind is an error, not a false status. Ordinary messages
  keep their current format, so that stored ones can still be read.
- The status comes only from messages that have been decrypted. It is not stored a second time.
- The numbers of the messages must count from 1 without gaps. Otherwise someone could delete an early acknowledgement in
  the database, which moves the feedback deadline and can make late feedback look like it was in time.

## Alternatives
- **A date or checkbox on the case:** simpler to query, but it can say that something was done when the reporter got
  nothing. It also needs protection of its own against changes.
- **An automatic acknowledgement when the report is submitted:** no deadline is missed, and the receipt page already says
  that the report was received. But it says nothing about whether a person has seen the report. It would also start the
  3 months at once. We have not checked whether it is enough legally. It can be added later as the same kind of message.
- **Counting feedback from a late acknowledgement:** closer to the wording, but a handler could move their own deadline.
- **Withdrawing a message sent as the wrong kind:** corrects mistakes, but the reporter may already have read it, and
  there is no audit log yet to show the change.

## Consequences
- A message sent as feedback by mistake closes the deadline, and only a new message can explain it. Confirming first makes
  this less likely. Revisit it when the audit log exists ([ADR 0008](0008-audit-log.md)).
- Acknowledgements given in another way, such as at a meeting, cannot be recorded.
- The kind can be read in the database without a key, like the author and date. It shows how far a case has come.
- If someone deletes the last messages of a case in the database, there is no error until there is an audit log. The
  status can become open or overdue again. If the acknowledgement was deleted and the case is used afterwards, the
  feedback deadline can also move later, so that late feedback looks like it was in time. Other deletions are noticed.
- A case that nobody is assigned to gets no acknowledgement, and nobody is reminded. Both need their own solution.
- The list decrypts every message of every assigned case. That is more work, but the list and the opened case then
  show the same deadlines for the same stored messages.
- The suggested acknowledgement is in the language of the handler's interface. The reporter's language is not stored.
  This replaces the template key that [ADR 0010](0010-internationalization.md) describes.
- `feedback_due` changes, and the reporter may see an earlier feedback date after an early acknowledgement.
- No lawyer has reviewed this reading of the statute.
