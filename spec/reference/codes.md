# Codes

## Purpose

The closed list of errors, with what the person reads. The texts in Spanish and English are in the catalog,
and the CI compares this table with the code (ERR-1.7).

**Depends on:** `../behavior/errors.md`.

What did not happen (ERR-1.3) is, where the sentence does not say it, "Nothing was changed". A version carries only
the codes that it can give.

| Code | Class | What happened | What to do |
|---|---|---|---|
| `NUC_API_BODY` | `invalid` | The body does not have the expected form | Correct the field it names |
| `NUC_API_INTERNAL` | `internal` | Something failed inside | Repeat it once; then give the number of the request |
| `NUC_API_KEY_REUSED` | `conflict` | That key was already used for another request | Use a new one |
| `NUC_API_ROUTE` | `not_found` | That address does not exist | Look at the list of routes |
| `NUC_API_STATE_CHANGED` | `conflict` | Somebody changed it in the meantime | Read it again |
| `NUC_API_TOO_MANY` | `limit` | Too many requests at once | Wait what it says |
| `NUC_API_VERSION` | `invalid` | That version is not served | Use one it names |
| `NUC_APR_ADMIN_NOT_ACCEPTED` | `not_allowed` | You are in the group, but another administrator has not accepted you yet, or it was less than 24 hours ago | Ask one of them |
| `NUC_APR_ALREADY_ENROLLED` | `conflict` | There was already a passkey in this installation | Use another passkey, or that of an administrator |
| `NUC_APR_DIFFERENT` | `conflict` | What was approved is not what was going to be done. Nothing was done | Look at the new proposal |
| `NUC_APR_EXPIRED` | `conflict` | The approval or the proposal expired. Nothing was done | Ask for it again |
| `NUC_APR_LAST_ADMINISTRATOR` | `conflict` | It would leave nobody able to administer. Nothing changed | Accept another administrator first |
| `NUC_APR_NOT_ALLOWED` | `not_allowed` | You may not do that change | Send it to whoever may |
| `NUC_APR_OUTCOME_UNKNOWN` | `conflict` | It is not known whether it was done | Look at the place it names before repeating |
| `NUC_APR_PASSKEY_WAITING` | `not_allowed` | That passkey is new and cannot sign yet | Wait what it says, or use another |
| `NUC_APR_PERSON_ONLY` | `not_allowed` | Only a person can approve, on the address of Nucifraga | Open that address |
| `NUC_APR_REHEARSAL_FAILED` | `invalid` | The rehearsal failed, so it is not proposed | Look at what failed |
| `NUC_APR_SIGNATURE_USED` | `not_allowed` | That signature was already used or expired. Nothing was done | Approve again |
| `NUC_APR_STALE` | `conflict` | Somebody changed the target. Nothing was done | Look at the new proposal |
| `NUC_AUD_BROKEN` | `internal` | The record was altered or is damaged. Only reading is possible | Call the administrator; `audit verify` names the place |
| `NUC_AUD_CANNOT_RECORD` | `unavailable` | It cannot be recorded, so it was not done | Look at the storage |
| `NUC_AUD_NO_OUTSIDE_COPY` | `unavailable` | The outside copy of the record is late, or there is nowhere to make it | Look at the outside place |
| `NUC_CAL_GRAIN` | `invalid` | The two figures have different detail | Ask for both with the same one |
| `NUC_CAL_NOT_ADDITIVE` | `invalid` | That cannot be added | It is asked again with the right detail |
| `NUC_CAL_NO_SKILL` | `invalid` | No projection is better than repeating the last season | The simple one is shown |
| `NUC_CAL_TOO_FEW` | `invalid` | There is too little data to say it | Wait, or widen the period |
| `NUC_CAL_UNIT` | `invalid` | The two figures have different units | Ask for them in the same one |
| `NUC_CAP_LEVEL_LOWERED` | `invalid` | That protection cannot be lowered. Nothing changed | Leave it as it was, or raise it |
| `NUC_CNX_CONTRACT` | `unavailable` | A module answered something unexpected, which is not used | Compare the versions |
| `NUC_CNX_TIMEOUT` | `unavailable` | A module took too long | Try again |
| `NUC_CNX_UNAVAILABLE` | `unavailable` | A module does not answer | Look at its state |
| `NUC_CNX_VERSION` | `unavailable` | That function is not in the installed version of the module | Upgrade the module |
| `NUC_DEL_COMMAND_LATER` | `invalid` | That command comes in a later version | Use the version it names |
| `NUC_DEL_COMMAND` | `invalid` | That command does not exist or is badly written | Look at the forms it shows |
| `NUC_DEL_CONFIGURATION` | `invalid` | The configuration has an error. It does not start | Correct the key it names |
| `NUC_DEL_LISTEN` | `unavailable` | It cannot listen on that address | Free the port or change it |
| `NUC_DEL_NOT_ANSWERING` | `unavailable` | The service does not answer | Look at whether it is started, and at its last log line |
| `NUC_DEL_STATE_NEWER` | `conflict` | The data is of a newer version. Nothing was touched | Use that version, or restore its copy |
| `NUC_IDN_FRESH_REQUIRED` | `not_signed_in` | This needs a sign-in of just now | Sign in again |
| `NUC_IDN_GRANT_ENDED` | `not_signed_in` | The permission to act for you ended | Give it again |
| `NUC_IDN_LOCAL_ONLY` | `invalid` | That mode works only on this computer. It does not start | Listen on this computer, or use a provider |
| `NUC_IDN_NOTICE` | `invalid` | The notice of sign-out is not valid | Look at the client of Nucifraga in the provider |
| `NUC_IDN_NO_DELEGATION` | `unavailable` | The provider does not let Nucifraga act for you | Call the administrator |
| `NUC_IDN_PROGRAM_NOT_REGISTERED` | `not_allowed` | The administrator did not register that program, or not for this data | Ask the administrator |
| `NUC_IDN_STATEMENT` | `not_signed_in` | What the host says of you is not valid | Reload the page |
| `NUC_IDN_TOKEN` | `not_signed_in` | The token is not valid | Obtain another |
| `NUC_LAW_USE` | `not_allowed` | It does not evaluate or decide about identified persons | Look at the figure and decide it yourself |
| `NUC_LIM_ALLOWANCE` | `limit` | The allowance is used up | It says when it renews |
| `NUC_LIM_PROPOSALS` | `limit` | That program already has too many proposals waiting for this person | Wait until they are decided |
| `NUC_LIM_QUEUE_FULL` | `limit` | There are too many missions waiting | Try again later |
| `NUC_LIM_TOO_LARGE` | `invalid` | It is larger than what is admitted | Send less |
| `NUC_MOD_CLASS` | `not_allowed` | That model may not receive this data. Nothing left | Use another model, or ask the administrator |
| `NUC_MOD_INVALID` | `refused_by_model` | The model answered something that is not valid, and it was discarded | Try again |
| `NUC_MOD_NONE` | `unavailable` | There is no AI model configured | Ask a precise question, or call the administrator |
| `NUC_MOD_NOT_QUALIFIED` | `not_allowed` | That model did not pass the exam for that work | Choose another |
| `NUC_MOD_REFUSED` | `refused_by_model` | The provider of the model refused to answer | Say it in another way |
| `NUC_MOD_UNAVAILABLE` | `unavailable` | No model answers | Try again |
| `NUC_PCE_OWN_ADDRESS` | `not_allowed` | That is done only on the address of Nucifraga | Open that address |
| `NUC_PLA_ENVELOPE` | `not_allowed` | The plan wanted something that was not asked for | Widen the request, if it is right |
| `NUC_PLA_FORM` | `invalid` | The plan is badly made | It is made again |
| `NUC_PLA_GAVE_UP` | `refused_by_model` | No valid plan was reached | Say it in another way |
| `NUC_PLA_LABEL` | `not_allowed` | A value of the data wanted to go where it may not | Confirm the value, if it is right |
| `NUC_PLA_LEVEL` | `not_allowed` | The plan wanted to change something without proposing it | It is made again |
| `NUC_PLA_LIMIT` | `invalid` | The plan is too large | Ask for less |
| `NUC_PLA_TYPE` | `invalid` | A value is not of the expected type | It is made again |
| `NUC_PLA_UNKNOWN_CAPABILITY` | `invalid` | That function does not exist or is not available yet | Look at what can be done |
| `NUC_PRV_ALREADY_DELETED` | `not_found` | It was already deleted | Nothing: it is done |
| `NUC_PRV_PRIVATE_CONVERSATION` | `not_allowed` | A private conversation keeps nothing and changes nothing | Open a normal one |
| `NUC_RUN_BRAKE` | `unavailable` | The administrator stopped the changes | Wait, or do it by hand in the module |
| `NUC_RUN_EXPIRED` | `conflict` | The mission waited too long for an answer | Ask again |
| `NUC_RUN_QUARANTINED` | `not_allowed` | It was stopped because of a sign of attack | The administrator has the case |
| `NUC_STO_DAMAGED` | `internal` | Something kept is damaged | Restore a copy |
| `NUC_STO_KEY` | `invalid` | That key does not open the data. Nothing was touched | Put the right installation key |
| `NUC_STO_LOCKED` | `conflict` | Another process uses the storage | Stop it first |
| `NUC_STO_NOTHING_KEPT` | `conflict` | There is no state kept from before a restore. Nothing was touched | Restore a backup of then |
| `NUC_STO_NOT_CONDITIONAL` | `invalid` | That storage does not prevent writing twice. It does not start | Use one of those tested |
| `NUC_STO_NOT_EMPTY` | `conflict` | The folder to write in is not empty. Nothing was touched | Give an empty one |
| `NUC_STO_REMOVALS_MISSING` | `unavailable` | The list of removed persons is missing after a restore. It is not open to persons | An administrator opens it to only reading, or waits for the outside place |
| `NUC_STO_UNAVAILABLE` | `unavailable` | The storage cannot be read or written | Look at the disk and its permissions |
