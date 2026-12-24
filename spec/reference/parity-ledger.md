# Parity ledger

## Purpose

Every function each module offers to a person, with its level (CAP-2), its way (CAP-3) and the module version from which that way works. Generated from the modules' own contracts read on 2026-12-23; never edited by hand. Before the version of `From`, the way is `awaited`; for the commands of Mergus, `guide` (MER-2.5). On one computer with Mergus alone, what says 1.4.0 can begin with its local door (REQ-1.8).

**Depends on:** `../kernel/capabilities.md`.

## Totals

| Module | Functions | direct | handoff | guide | Usable now, not only explained |
|---|---|---|---|---|---|
| accipiter | 69 | 63 | 0 | 6 | 21 |
| ceyx | 129 | 96 | 33 | 0 | 25 |
| mergus | 56 | 39 | 0 | 17 | 0 |
| menura | 8 | 8 | 0 | 0 | 8 |
| ornis | 15 | 0 | 0 | 15 | 0 |
| **All** | 277 | 206 | 33 | 38 | 54 |

## Accipiter (69)

| Function | Level | Way | From | Needs |
|---|---|---|---|---|
| Query (`POST /v1/query`) | `observe` | `direct` | 0.3.0 | — |
| Check and estimate (`POST /v1/query/check`) | `observe` | `direct` | 0.11.0 | — |
| Batch (`POST /v1/batch`) | `observe` | `direct` | 0.11.0 | — |
| Status of a request (`GET /v1/requests/{id}`) | `observe` | `direct` | 0.3.0 | — |
| Cancel a request (`DELETE /v1/requests/{id}`) | `observe` | `direct` | 0.3.0 | — |
| Result of a batch request (`GET /v1/requests/{id}/result`) | `observe` | `direct` | 0.11.0 | — |
| Open a session, now or in the past (`POST /v1/sessions`) | `observe` | `direct` | 0.4.0 | — |
| Describe the session (`GET /v1/sessions/current`) | `observe` | `direct` | 0.4.0 | — |
| Close the session (`DELETE /v1/sessions/current`) | `observe` | `direct` | 0.4.0 | — |
| News of the session (`GET /v1/sessions/current/news`) | `observe` | `direct` | 0.4.0 | — |
| Renew the session (`POST /v1/sessions/current/renew`) | `observe` | `direct` | 0.4.0 | — |
| Session summary (`GET /v1/sessions/current/summary`) | `observe` | `direct` | 0.6.0 | — |
| Retrieve a receipt (`GET /v1/receipts/{id}`) | `observe` | `direct` | 0.3.0 | — |
| Verify a receipt (`POST /v1/receipts/verify`) | `observe` | `direct` | 0.6.0 | — |
| Compare two requests (`POST /v1/receipts/compare`) | `observe` | `direct` | 0.6.0 | — |
| See the full receipt (`GET /v1/receipts/{id}/full`) | `observe` | `direct` | 0.6.0 | — |
| See the technical receipt (`GET /v1/receipts/{id}/technical`) | `observe` | `direct` | 0.6.0 | — |
| Catalog, complete or as a list (`GET /v1/catalog`) | `observe` | `direct` | 0.7.0 | — |
| See one element (`POST /v1/catalog/element`) | `observe` | `direct` | 0.7.0 | — |
| Search (`POST /v1/catalog/search`) | `observe` | `direct` | 0.7.0 | — |
| What can be combined (`POST /v1/catalog/combinable`) | `observe` | `direct` | 0.7.0 | — |
| News of the model (`GET /v1/catalog/changes`) | `observe` | `direct` | 0.7.0 | — |
| Values of a field (`POST /v1/values`) | `observe` | `direct` | 0.7.0 | — |
| Search by value (`POST /v1/values/search`) | `observe` | `direct` | 0.7.0 | — |
| Freshness (`GET /v1/freshness`) | `observe` | `direct` | 0.7.0 | — |
| Capabilities (`GET /v1/capabilities`) | `observe` | `direct` | 0.7.0 | — |
| Explain (`POST /v1/explain`) | `observe` | `direct` | 0.7.0 | — |
| My queries (`GET /v1/audit/mine`) | `observe` | `direct` | 0.5.0 | — |
| Search the audit log (`POST /v1/audit/search`) | `observe` | `direct` | 0.5.0 | — |
| Verify integrity (`POST /v1/audit/verify`) | `observe` | `direct` | 0.5.0 | — |
| Usage statistics (`GET /v1/usage`) | `observe` | `direct` | 0.5.0 | — |
| Create a background query (`POST /v1/jobs`) | `observe` | `direct` | 0.11.0 | — |
| List one's own jobs (`GET /v1/jobs`) | `observe` | `direct` | 0.11.0 | — |
| 'Status of a job (accepts Prefer: wait)' (`GET /v1/jobs/{id}`) | `observe` | `direct` | 0.11.0 | — |
| Cancel a job (`DELETE /v1/jobs/{id}`) | `observe` | `direct` | 0.11.0 | — |
| Collect the result of a job (`GET /v1/jobs/{id}/result`) | `observe` | `direct` | 0.11.0 | — |
| Create an export (`POST /v1/exports`) | `observe` | `direct` | 0.11.0 | — |
| Status of an export (`GET /v1/exports/{id}`) | `observe` | `direct` | 0.11.0 | — |
| Download an exported file (`GET /v1/exports/{id}/file`) | `observe` | `direct` | 0.11.0 | — |
| Create a set of pages (`POST /v1/pages`) | `observe` | `direct` | 0.11.0 | — |
| One page (`GET /v1/pages/{id}/{n}`) | `observe` | `direct` | 0.11.0 | — |
| Status (`GET /v1/admin/status`) | `observe` | `direct` | 0.12.0 | — |
| Requests queued or executing (`GET /v1/admin/requests`) | `observe` | `direct` | 0.12.0 | — |
| Cancel any request (`DELETE /v1/admin/requests/{id}`) | `change` | `direct` | 0.12.0 | REQ-3.10 |
| Alarms (`GET /v1/admin/alarms`) | `observe` | `direct` | 0.12.0 | — |
| Acknowledge an alarm (`POST /v1/admin/alarms/{id}/acknowledge`) | `change` | `direct` | 0.12.0 | REQ-3.10 |
| Reload the configuration (`POST /v1/admin/config/reload`) | `change` | `direct` | 0.12.0 | REQ-3.10 |
| See the models (`GET /v1/admin/models`) | `observe` | `direct` | 0.3.0 | — |
| Register a model (`POST /v1/admin/models`) | `change` | `direct` | 0.3.0 | — |
| Rehearse a model (`POST /v1/admin/models/{version}/rehearse`) | `prepare` | `direct` | 0.12.0 | — |
| Propose a model for activation (`POST /v1/admin/models/{version}/propose`) | `change` | `direct` | 0.3.0 | REQ-3.10 |
| Approve a proposed model (`POST /v1/admin/models/{version}/approve`) | `reserved` | `guide` | 0.3.0 | REQ-3.6 |
| Activate a model (`POST /v1/admin/models/{version}/activate`) | `reserved` | `guide` | 0.3.0 | REQ-3.6 |
| Withdraw a model (`POST /v1/admin/models/{version}/withdraw`) | `reserved` | `guide` | 0.12.0 | REQ-3.6 |
| Roll back to the previous model (`POST /v1/admin/models/rollback`) | `reserved` | `guide` | 0.12.0 | REQ-3.6 |
| State of the data (`GET /v1/admin/publications`) | `observe` | `direct` | 0.12.0 | — |
| Usage of the cache (`GET /v1/admin/cache`) | `observe` | `direct` | 0.8.0 | — |
| Purge the cache (`POST /v1/admin/cache/purge`) | `change` | `direct` | 0.8.0 | REQ-3.10 |
| Read the warm plan (`GET /v1/admin/warm-plan`) | `observe` | `direct` | 0.12.0 | — |
| Replace the warm plan (`PUT /v1/admin/warm-plan`) | `change` | `direct` | 0.12.0 | REQ-3.10 |
| Rotate a key (`POST /v1/admin/keys/{use}/rotate`) | `reserved` | `guide` | 0.12.0 | REQ-3.6 |
| Revoke a key (`POST /v1/admin/keys/{use}/revoke`) | `reserved` | `guide` | 0.12.0 | REQ-3.6 |
| Drain this replica (`POST /v1/admin/drain`) | `change` | `direct` | 0.12.0 | REQ-3.10 |
| Repeat a past request (`POST /v1/admin/repeat`) | `observe` | `direct` | 0.12.0 | — |
| This description (`GET /v1/openapi.json`) | `observe` | `direct` | 0.3.0 | — |
| Protected resource metadata (RFC 9728) (`GET /.well-known/oauth-protected-resource`) | `observe` | `direct` | 0.2.0 | — |
| Public keys that sign receipts (JWKS) (`GET /.well-known/accipiter-receipt-keys`) | `observe` | `direct` | 0.3.0 | — |
| Liveness (`GET /healthz`) | `observe` | `direct` | 0.2.0 | — |
| Readiness (`GET /readyz`) | `observe` | `direct` | 0.2.0 | — |

## Ceyx (129)

| Function | Level | Way | From | Needs |
|---|---|---|---|---|
| `GET /capabilities` | `observe` | `direct` | 0.15.0 | — |
| `GET /me` | `observe` | `direct` | 0.15.0 | — |
| `PATCH /me` | `change` | `handoff` | 0.2.0 | REQ-4.14 |
| `GET /me/sessions`; `DELETE /me/sessions/{session}` | `change` | `handoff` | 0.2.0 | REQ-4.4 |
| `GET /folders`; `GET /folders/{folder}` | `observe` | `direct` | 0.15.0 | — |
| `GET /entries` | `observe` | `direct` | 0.15.0 | — |
| `POST /search` | `observe` | `direct` | 0.15.0 | — |
| `GET /entries/{entry}` | `observe` | `direct` | 0.15.0 | — |
| `GET /entries/{entry}/versions` | `observe` | `direct` | 0.15.0 | — |
| `GET /entries/{entry}/versions/{version}` | `observe` | `direct` | 0.15.0 | — |
| `GET /entries/{entry}/draft` | `observe` | `direct` | 0.15.0 | — |
| `POST /entries/{entry}/images` | `prepare` | `direct` | 0.15.0 | — |
| `POST /entries/{entry}/check` | `prepare` | `direct` | 0.15.0 | — |
| `POST /intents` | `prepare` | `direct` | 0.15.0 | — |
| `GET /entries/{entry}/versions/{version}/images/{image}` | `observe` | `direct` | 0.15.0 | — |
| `GET /entries/{entry}/views`; `POST /entries/{entry}/views` | `prepare` | `direct` | 0.15.0 | — |
| `POST /views/{view}/acts` | `prepare` | `direct` | 0.15.0 | — |
| `POST /states`; `GET /states/{state}` | `observe` | `direct` | 0.15.0 | — |
| `POST /opens` | `observe` | `direct` | 0.15.0 | — |
| `DELETE /opens/{open}` | `observe` | `direct` | 0.15.0 | — |
| `POST /opens/{open}/panels` | `observe` | `direct` | 0.15.0 | — |
| `DELETE /opens/{open}/calls/{call}/asks/{ask}` | `observe` | `direct` | 0.15.0 | — |
| `POST /opens/{open}/exports` | `observe` | `direct` | 0.15.0 | — |
| `GET /exports/{export}`; `DELETE /exports/{export}` | `observe` | `direct` | 0.15.0 | — |
| `GET /opens/{open}/receipt`; `POST /receipts/verify`; `POST /receipts/compare` | `observe` | `direct` | 0.15.0 | — |
| `GET /events` | `observe` | `direct` | 0.15.0 | — |
| One's own activity (`GET /activity`) | `observe` | `direct` | 0.15.0 | — |
| Activity of other people (`GET /activity`) | `observe` | `handoff` | 0.3.0 | REQ-4.15 |
| `GET /links`; `POST /links`; `GET /links/{link}`; `POST /links/{link}/acts` | `reserved` | `handoff` | 0.16.0 | REQ-4.4 |
| `POST /downloads` | `observe` | `direct` | 0.15.0 | — |
| `GET /maps/{resource}/…` | `observe` | `direct` | 0.15.0 | — |
| Create: `empty` | `prepare` | `direct` | 0.15.0 | — |
| Create: `from_pattern` | `prepare` | `direct` | 0.15.0 | — |
| Create: `from_metric` | `prepare` | `direct` | 0.15.0 | — |
| Create: `duplicate` | `prepare` | `direct` | 0.15.0 | — |
| Create: `copy_on_conflict` | `prepare` | `direct` | 0.15.0 | — |
| Create: `import` | `prepare` | `direct` | 0.15.0 | — |
| Create: `save_library_panel` | `change` | `direct` | 0.15.0 | — |
| Entry: `rename` | `change` | `handoff` | 0.3.0 | REQ-4.14 |
| Entry: `set_tags` | `change` | `handoff` | 0.3.0 | REQ-4.14 |
| Entry: `move` | `change` | `handoff` | 0.3.0 | REQ-4.14 |
| Entry: `publish` | `change` | `handoff` | 0.5.0 | REQ-4.4 |
| Entry: `restore` | `change` | `handoff` | 0.5.0 | REQ-4.4 |
| Entry: `delete` | `change` | `handoff` | 0.3.0 | REQ-4.4 |
| Entry: `recover` | `change` | `handoff` | 0.3.0 | REQ-4.4 |
| Entry: `endorse` | `change` | `handoff` | 0.3.0 | REQ-4.4 |
| Entry: `remove_endorsement` | `change` | `handoff` | 0.3.0 | REQ-4.4 |
| Entry: `download_definition` | `observe` | `direct` | 0.15.0 | — |
| Folder: `create_folder` | `change` | `handoff` | 0.3.0 | REQ-4.4 |
| Folder: `rename_folder` | `change` | `handoff` | 0.3.0 | REQ-4.4 |
| Folder: `move_folder` | `change` | `handoff` | 0.3.0 | REQ-4.4 |
| Folder: `delete_folder` | `change` | `handoff` | 0.3.0 | REQ-4.4 |
| Folder: `recover_folder` | `change` | `handoff` | 0.3.0 | REQ-4.4 |
| Folder: `set_grants` | `reserved` | `handoff` | 0.3.0 | REQ-4.4 |
| Folder: `reassign_personal_folder` | `reserved` | `handoff` | 0.3.0 | REQ-4.4 |
| Link: `create_link` | `reserved` | `handoff` | 0.16.0 | REQ-4.4 |
| Link: `change_link` | `reserved` | `handoff` | 0.16.0 | REQ-4.4 |
| Link: `renew_link` | `reserved` | `handoff` | 0.16.0 | REQ-4.4 |
| Link: `revoke_link` | `reserved` | `handoff` | 0.16.0 | REQ-4.4 |
| Link: `move_link_version` | `reserved` | `handoff` | 0.16.0 | REQ-4.4 |
| Edit: `set_dashboard` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_interactions` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_default_view` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `add_view` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_view` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `remove_view` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `move_view` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `use_design_defaults` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `accept_finding` | `change` | `direct` | 0.15.0 | — |
| Edit: `withdraw_acceptance` | `change` | `direct` | 0.15.0 | — |
| Edit: `return_to_version` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `add_tab` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_tab` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `remove_tab` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `add_tab_group` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `remove_tab_group` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `rename` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `move_in_structure` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `add_panel` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_panel` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `remove_panel` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `duplicate_panel` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `place_panel` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_panel_type` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_place` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_data` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_option` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_format_rules` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_text` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `copy_look` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `link_library_panel` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `unlink_library_panel` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `add_image` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `remove_image` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `replace_item` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `add_filter` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_filter` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `remove_filter` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `move_filter` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_scope` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `add_choice` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_choice` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `remove_choice` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `move_choice` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_cross_filter` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_drill` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_condition` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_detail_window` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_button` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_screen_order` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `hide_on_screen` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `return_to_automatic` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `add_note` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `set_note` | `prepare` | `direct` | 0.15.0 | — |
| Edit: `remove_note` | `prepare` | `direct` | 0.15.0 | — |
| Model: `GET /model/catalog` | `observe` | `direct` | 0.15.0 | — |
| Model: `POST /model/combinable` | `observe` | `direct` | 0.15.0 | — |
| Model: `POST /model/values` | `observe` | `direct` | 0.15.0 | — |
| Model: `GET /model/freshness` | `observe` | `direct` | 0.15.0 | — |
| Model: `GET /model/news` | `observe` | `direct` | 0.15.0 | — |
| Model: `POST /model/estimate` | `observe` | `direct` | 0.15.0 | — |
| Administration: `GET /admin/people` (`order`, `after`) | `observe` | `handoff` | 0.3.0 | REQ-4.15 |
| Administration: `GET /admin/people/{person}/sessions` | `observe` | `handoff` | 0.3.0 | REQ-4.15 |
| Administration: `DELETE /admin/people/{person}/sessions/{session}` | `reserved` | `handoff` | 0.3.0 | REQ-4.4 |
| Administration: `POST /admin/people/{person}/forget` | `reserved` | `handoff` | 0.3.0 | REQ-4.4 |
| Administration: `GET /admin/personal_folders` (`after`) | `observe` | `handoff` | 0.3.0 | REQ-4.15 |
| Administration: `GET /admin/health` | `observe` | `handoff` | 0.3.0 | REQ-4.15 |
| Administration: `POST /admin/activity/verify` (`from`, `to`) | `observe` | `handoff` | 0.3.0 | REQ-4.15 |
| Administration: `GET /admin/activity/download` (`from`, `to`) | `observe` | `handoff` | 0.3.0 | REQ-4.15 |

## Mergus (56)

| Function | Level | Way | From | Needs |
|---|---|---|---|---|
| `mergus init` | `prepare` | `guide` | 0.8.0 | Only on that computer, by its nature |
| `mergus new model` | `prepare` | `direct` | 1.4.0 | REQ-1.1, REQ-1.12 |
| `mergus add source` | `prepare` | `direct` | 1.4.0 | REQ-1.1, REQ-1.12 |
| `mergus validate` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus plan` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus explain` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus preview` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus dev` | `prepare` | `direct` | 1.4.0 | REQ-1.1, REQ-1.12 |
| `mergus run` | `change` | `direct` | 1.4.0 | REQ-1.11 |
| `mergus backfill` | `change` | `direct` | 1.4.0 | REQ-1.11 |
| `mergus config` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus suggest` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus mv` | `prepare` | `direct` | 1.4.0 | REQ-1.1, REQ-1.12 |
| `mergus fmt` | `prepare` | `direct` | 1.4.0 | REQ-1.1, REQ-1.12 |
| `mergus contract lock` | `prepare` | `direct` | 1.4.0 | REQ-1.1, REQ-1.12 |
| `mergus ls` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus extension` | `prepare` | `direct` | 1.4.0 | REQ-1.1, REQ-1.12 |
| `mergus python` | `change` | `guide` | 0.9.0 | REQ-1.6 |
| `mergus preset` | `prepare` | `direct` | 1.4.0 | REQ-1.1, REQ-1.12 |
| `mergus diff` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus promote` | `change` | `direct` | 1.4.0 | REQ-1.11 |
| `mergus rollback` | `change` | `direct` | 1.4.0 | REQ-1.11 |
| `mergus ui` | `observe` | `guide` | 0.10.0 | Only on that computer, by its nature |
| `mergus status` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus why` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus lineage` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus audit` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus schedule` | `change` | `direct` | 1.4.0 | REQ-1.11 |
| `mergus source test` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus source record` | `prepare` | `direct` | 1.4.0 | REQ-1.1, REQ-1.12 |
| `mergus backup` | `change` | `guide` | 0.12.0 | REQ-1.6 |
| `mergus restore` | `reserved` | `guide` | 0.12.0 | REQ-5.12, or its command without `ornis` |
| `mergus restore-table` | `reserved` | `guide` | 1.4.0 | REQ-1.6 |
| `mergus migrate` | `change` | `guide` | 0.9.0 | REQ-5.12, or its command without `ornis` |
| `mergus upgrade` | `change` | `guide` | 0.12.0 | REQ-5.12, or its command without `ornis` |
| `mergus secret` | `reserved` | `guide` | 0.8.0 | REQ-1.6 |
| `mergus doctor` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus audit verify` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus forget` | `reserved` | `guide` | 1.1.0 | REQ-1.6 |
| `mergus explain <code>` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus schema` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus completions` | `observe` | `guide` | 0.13.0 | Only on that computer, by its nature |
| `mergus docs` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus self update` | `change` | `guide` | 0.12.0 | REQ-5.12, or its command without `ornis` |
| `mergus bug-report` | `prepare` | `guide` | 0.12.0 | Only on that computer, by its nature |
| `mergus profile` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus describe` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus review` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus secret set` | `reserved` | `guide` | 0.8.0 | REQ-1.6 |
| `mergus secret rotate` | `reserved` | `guide` | 0.12.0 | REQ-1.6 |
| `mergus schedule pause` | `change` | `direct` | 1.4.0 | REQ-1.11 |
| `mergus schedule resume` | `change` | `direct` | 1.4.0 | REQ-1.11 |
| `mergus run status` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus schedule status` | `observe` | `direct` | 1.4.0 | REQ-1.1, REQ-1.2 |
| `mergus backup verify` | `observe` | `guide` | 0.9.0 | REQ-1.6 |
| `mergus backup runbook` | `observe` | `guide` | 0.9.0 | Only on that computer, by its nature |

## Menura (8)

| Function | Level | Way | From | Needs |
|---|---|---|---|---|
| `menura compile` | `observe` | `direct` | 1.6.2 | — |
| `menura dependencies` | `observe` | `direct` | 1.6.2 | — |
| `menura describe` | `observe` | `direct` | 1.6.2 | — |
| `menura diff` | `observe` | `direct` | 1.6.2 | — |
| `menura explain` | `observe` | `direct` | 1.6.2 | — |
| `menura integrity-checks` | `observe` | `direct` | 1.6.2 | — |
| `menura migrate` | `prepare` | `direct` | 1.6.2 | — |
| `menura validate` | `observe` | `direct` | 1.6.2 | — |

## Ornis (15)

| Function | Level | Way | From | Needs |
|---|---|---|---|---|
| See the state and versions (ADM-2) | `observe` | `guide` | to confirm | REQ-5.7 |
| People and roles (ACS, IDP-5.2) | `reserved` | `guide` | to confirm | REQ-5.12 |
| Upgrade (UPG-1) | `change` | `guide` | to confirm | REQ-5.12 |
| Back up now, restore test (BKP-1, BKP-3) | `change` | `guide` | to confirm | REQ-5.12 |
| Restore or move (BKP-5) | `reserved` | `guide` | to confirm | REQ-5.12 |
| Pause (ADM-3) | `change` | `guide` | to confirm | REQ-5.12 |
| Rescue (ADM-5) | `reserved` | `guide` | to confirm | Only on its console, by design |
| Record of `ornis` (ADM-6) | `observe` | `guide` | to confirm | REQ-5.7 |
| Change provider or address (IDP-6, NET-1) | `reserved` | `guide` | to confirm | REQ-5.12 |
| Growth assistant (GRW-1) | `reserved` | `guide` | to confirm | REQ-5.12 |
| Uninstall (ADM-8) | `reserved` | `guide` | to confirm | Only on its console, by design |
| Certificates (ADM-2.2) | `change` | `guide` | to confirm | REQ-5.12 |
| Rotate keys (ADM-2.2) | `reserved` | `guide` | to confirm | REQ-5.12 |
| Outside copy of the seals (ADM-2.2) | `change` | `guide` | to confirm | REQ-5.12 |
| Diagnostic report (ADM-2.2) | `prepare` | `guide` | to confirm | REQ-5.12 |

