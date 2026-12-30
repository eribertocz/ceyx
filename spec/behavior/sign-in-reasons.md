# 8.2 Sign-in (continued): a sign-in that explains itself

Why a sign-in was refused, told to whoever runs the server and never to whoever tries to enter. The
person sees the screens of SGN-10.1, which do not change, and their request identifier leads to the
line of the log. The rest of the chapter is in [`sign-in.md`](sign-in.md).

## SGN-12 The reason in the log

- **SGN-12.1.** **One line for each refusal.** Every sign-in refused by the provider, by a check of Ceyx or by the
  roles leaves one line in the form of CON-45.5, at the start as at the return: `message` `sign_in_refused.` and a name, `code`
  and `request_id`. Those of `CYX_SIGN_TOO_MANY_ATTEMPTS` leave none, so that a flood of starts does not
  become a flood of lines; a failure of the store or of the activity log keeps the line it has. When the provider answered, `neighbor_status` is its status and
  `neighbor_code` the one of SGN-12.4.
- **SGN-12.2.** **The names this rule adds**, besides those of the attempt and of the checks of the ID token:

  | Name | When | Level |
  |---|---|---|
  | `no_role` | The person brought groups and none gives a role (SGN-3.8) | `info` |
  | `no_groups` | The claim of the groups is missing or is not a list of texts (SGN-6.3); an empty list is one, and gives `no_role` | `warn` |
  | `discovery_failed` | The discovery document has no answer, an error answer or one that is not a document (SGN-2.2) | `warn` |
  | `keys_failed` | The keys of the provider cannot be read, and none kept serves (SGN-2.2) | `warn` |
  | `pushed_request_refused` | The provider answered the pushed request with an error (SGN-3.4) | `warn` |
  | `pushed_request_failed` | The pushed request had no answer, or one without `request_uri` | `warn` |
- **SGN-12.3.** **What the installation has wrong is a warning.** `provider_error` and `exchange_failed` are at level
  `warn` too, except `provider_error` with the code `access_denied` or `login_required`, which is
  something the person did: `info`. A wrong client secret reads as `exchange_failed` or
  `pushed_request_refused` with `neighbor_code` `invalid_client`.
- **SGN-12.4.** **Only codes of the standards.** `neighbor_code` is the member or parameter `error` of the
  provider only when it is one of these, by exact text; any other is written as `unrecognized`, and
  none when there was no `error`: `invalid_request`, `unauthorized_client`, `access_denied`,
  `unsupported_response_type`, `invalid_scope`, `server_error`, `temporarily_unavailable`,
  `invalid_client`, `invalid_grant`, `unsupported_grant_type` (RFC 6749), `invalid_target` (RFC 8707),
  `interaction_required`, `login_required`, `account_selection_required`, `consent_required`,
  `invalid_request_uri`, `invalid_request_object`, `request_not_supported`,
  `request_uri_not_supported`, `registration_not_supported` (OpenID Connect Core 3.1.2.6). Never its
  description, its address nor any other value of its answer (SGN-1.3).
- **SGN-12.5.** **A scope that was not given.** The token answer of a sign-in may give fewer scopes than
  SGN-5.1 asks. The person enters, and each scope of Accipiter that is missing leaves one line at level
  `warn`, with `message` `sign_in_scope_missing.accipiter_discover`,
  `sign_in_scope_missing.accipiter_query` or `sign_in_scope_missing.accipiter_background`, and
  `request_id`. An answer without `scope` gave what was asked (RFC 6749, 5.1).
- **SGN-12.6.** **The length of `accipiter.resource`** is 1 to 2 048 characters: it is an address or a name
  of the provider, never cut at 64.
- **SGN-12.7.** **The guide** (`docs/installation.md`) has, under the identity provider, a table with each name of
  SGN-12.2, SGN-12.3 and SGN-12.5, what it means and how to correct it; and it says that Ceyx never asks for
  the scope `groups`, so the provider sends that claim with `openid`.

## Test cases

| # | Input | Expected | Rule |
|---|---|---|---|
| 1 | A return of a person in no mapped group; of one whose token has no claim of groups; whose claim is a text | One line `sign_in_refused.no_role`, `info`; `sign_in_refused.no_groups`, `warn`, in the other two; the same screen "No role" in the three | SGN-12.1, SGN-12.2 |
| 2 | A start with the discovery unreachable; answering 500; answering a page of HTML | One line `sign_in_refused.discovery_failed`, with `neighbor_status` 500 in the second and 200 in the third, none in the first | SGN-12.2 |
| 3 | A wrong client secret, with and without pushed requests | `pushed_request_refused` and `exchange_failed`, each with `neighbor_code` `invalid_client` and the status 401 | SGN-12.3 |
| 4 | The return with `error=invalid_scope`; with `error=access_denied`; with `error=<b>x</b>` and an `error_description` | `provider_error` with `invalid_scope`, `warn`; with `access_denied`, `info`; with `unrecognized`, and nothing of the text or of the description in any line | SGN-12.3, SGN-12.4 |
| 5 | 21 starts in a minute from one address; the same with the discovery unreachable | The one over the limit leaves no line; 20 lines `sign_in_refused.discovery_failed`, and none for the 21st, which is `CYX_SIGN_TOO_MANY_ATTEMPTS` | SGN-12.1, SGN-3.19 |
| 6 | A token answer with `scope` `openid accipiter:discover`; without `scope` | The person enters, and one line `sign_in_scope_missing.accipiter_query`; no line | SGN-12.5 |
| 7 | `accipiter.resource` of 73 characters; of 2 048; of 2 049 | Accepted; accepted; `CYX_ADM_CONFIG_INVALID` at its key | SGN-12.6 |
| 8 | The names of the code against the table of the guide | The same set | SGN-12.7 |
