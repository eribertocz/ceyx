# Installation guide

This guide is a deliverable of every release (ADM-9.1). It states no rule of its own: every
number and every requirement in it cites the rule of the specification it comes from. Each
part enters the guide in the version whose rules it describes, and the guide is complete in
0.20.0 (ADM-9.2). This edition covers 0.4.0: the configuration and its secrets, the keys of
Ceyx, the identity provider, the proxy, the service manager, the technical log and the backups.

## Contents

1. [The configuration](#1-the-configuration)
2. [The keys of Ceyx](#2-the-keys-of-ceyx)
3. [The identity provider](#3-the-identity-provider)
4. [Accipiter](#4-accipiter)
5. [The proxy](#5-the-proxy)
6. [Checking the installation](#6-checking-the-installation)
7. [Verifying the files of a release](#7-verifying-the-files-of-a-release)
8. [Running Ceyx as a service](#8-running-ceyx-as-a-service)
9. [Backups](#9-backups)

## 1. The configuration

Ceyx reads one configuration file in TOML. Every command that needs it takes its path from
`--config`, or else from the environment variable `CEYX_CONFIG`. A change of configuration takes
effect on restart (ADM-2.4).

The file holds only the keys of the registry of CFG; any other key is refused (CFG-1.2). The
command `ceyx schema` prints the schema of the file (ADM-7.7), and `ceyx check --print` prints
the effective configuration, every default included, once the file is valid (ADM-2.3, CFG-1.6).
Every key, its kind, its bounds and its default are in CFG; this guide names keys only by
reference to it.

### Secrets

A secret is never written in the file. The key of a secret holds a reference to where it is
read (CFG-1.4):

- `{ file = "<path>" }`: the content of a file;
- `{ env = "<NAME>" }`: the value of an environment variable, whose name is made of capital
  letters, digits and underscores and does not start with a digit.

For `server.tls_certificate` and `server.tls_key`, an absolute path written alone is the same as
`{ file = "<path>" }` (REL-3.2). For `keys.sessions` and `keys.signing`, one secret alone is a
list of one (REL-3.6).

Ceyx never prints or logs a secret (PRI-15, ADM-6.3).

Keep the files of the secrets in a folder that survives a restart of the machine, such as
`/etc/ceyx/`, never under `/run` or `/tmp`, which a restart empties. Each one is readable by the user
that runs Ceyx and by nobody else. On Linux, with the user `ceyx` and once its files are there:

```sh
chown root:root /etc/ceyx && chmod 755 /etc/ceyx
chown ceyx:ceyx /etc/ceyx/*.pem /etc/ceyx/*.key
chmod 400 /etc/ceyx/*.pem /etc/ceyx/*.key
```

Do the same with any other file a secret is read from.

### A minimal configuration of 0.4.0

The tables `storage`, `server`, `identity` and `keys` are required (CFG-1.9). With a local folder
as the store, a configuration of 0.4.0 can be as small as this:

```toml
[storage]
folder = "/srv/ceyx"

[server]
address = "https://ceyx.example.com"
tls_certificate = "/etc/ceyx/certificate.pem"
tls_key = "/etc/ceyx/key.pem"

[[identity.issuers]]
id = "people"
issuer = "https://id.example.com"
client_id = "ceyx"
client_secret = { env = "CEYX_CLIENT_SECRET" }

[keys]
sessions = { env = "CEYX_SESSION_KEY" }
signing = { file = "/etc/ceyx/signing.key" }

[accipiter]
address = "https://accipiter.example.com"

[roles.mapping]
ceyx-authors = "author"
everyone = "reader"
```

### Where the server listens

The server listens on the IP address `server.listen_address` and the port `server.listen_port`,
by default `127.0.0.1` and 8443: only this machine reaches it. To answer other machines, write
the address of the one interface it must use, or `0.0.0.0` or `::` for every one (REL-3.1). In
development mode the address is always one of this machine (REL-3.8).

### The authorities Ceyx trusts

Ceyx trusts the certificate authorities of the platform in every call it makes: to the identity
provider, to Accipiter, to the store and to the destinations of OTLP. When one of them has a
certificate signed by an authority of your company, name a file in `server.trusted_authorities`:
1 to 200 PEM `CERTIFICATE` blocks, at most 1 MiB. Ceyx trusts them besides those of the platform
(REL-3.3).

### From a configuration of 0.3.0

These keys of 0.3.0 leave in 0.4.0. Each is refused, with the key that replaces it (REL-3.9), so
the server does not start until the file is changed:

| Key of 0.3.0 | Replaced by |
|---|---|
| `server.listen` | `server.listen_address` and `server.listen_port` |
| `identity.issuer`, `identity.client_id`, `identity.client_secret`, `identity.client_key`, `identity.algorithms`, `identity.logout_hint`, `identity.groups_claim`, `identity.groups_from` | The same name in the first entry of `identity.issuers`, which also needs an `id` |

Every other key of 0.3.0 stays as it is. `accipiter.address` is new; a file of 0.3.0 starts without
it (REL-3.9). With it, `accipiter.resource` may be left out and has its value (REL-3.1).

One file of 0.3.0:

```toml
[storage]
folder = "/srv/ceyx"

[server]
address = "https://ceyx.example.com"
listen = "0.0.0.0:8443"
tls_certificate = { file = "/etc/ceyx/certificate.pem" }
tls_key = { file = "/etc/ceyx/key.pem" }

[identity]
issuer = "https://id.example.com"
client_id = "ceyx"
client_secret = { env = "CEYX_CLIENT_SECRET" }
groups_claim = "roles"

[keys]
sessions = [{ env = "CEYX_SESSION_KEY" }]
signing = [{ file = "/etc/ceyx/signing.pem" }]

[accipiter]
resource = "ceyx-accipiter"

[roles]
authors = ["ceyx-authors"]
readers = ["everyone"]
```

The same installation in 0.4.0:

```toml
[storage]
folder = "/srv/ceyx"

[server]
address = "https://ceyx.example.com"
listen_address = "0.0.0.0"
listen_port = 8443
tls_certificate = { file = "/etc/ceyx/certificate.pem" }
tls_key = { file = "/etc/ceyx/key.pem" }

[[identity.issuers]]
id = "people"
issuer = "https://id.example.com"
client_id = "ceyx"
client_secret = { env = "CEYX_CLIENT_SECRET" }
groups_claim = "roles"

[keys]
sessions = [{ env = "CEYX_SESSION_KEY" }]
signing = [{ file = "/etc/ceyx/signing.pem" }]

[accipiter]
address = "https://accipiter.example.com"
resource = "ceyx-accipiter"

[roles]
authors = ["ceyx-authors"]
readers = ["everyone"]
```

## 2. The keys of Ceyx

### The keys that protect sessions

`keys.sessions` is required, and holds from 1 to 4 secrets (CFG-3.24). Each one is a key of
32 bytes written as 64 lowercase hexadecimal digits, and no key is repeated (SGN-4.12).

- The first key of the list protects every new session; every key of the list still opens
  what was protected with it (SGN-4.12).
- To replace a key, add the new key first in the list and keep the old one after it; remove
  the old key only once the sessions it protected have ended (`session.longest`, CFG-3.10 to
  CFG-3.13). Restart the servers one by one; servers alive with different keys are shown in
  Health (ADM-2.4).

Generate each key with a cryptographically secure source of randomness, and keep it in a file
or an environment variable readable only by the user that runs Ceyx.

### The keys that sign

`keys.signing` is required from 0.3.0, and holds from 1 to 4 secrets (CFG-3.23). A configuration
of 0.2.0 has no such key: add it before the upgrade, or `ceyx serve` does not start. With these
keys Ceyx signs the daily digest of the activity log (SGN-11.1).

- Each one is a PEM file of at most 64 KiB with exactly one `PRIVATE KEY` block (PKCS #8), Ed25519
  or P-256 (CFG-3.23), or 64 lowercase hexadecimal digits, the 32 bytes of an Ed25519 private key
  (REL-3.6). No key is repeated (CFG-3.23).
- The first key of the list signs; the others are only published, at `/.well-known/ceyx-keys`
  (CFG-3.23, SGN-11.1).
- To replace a key, add the new key after the old one first, so that it is published before it
  is used; then put it first. Keep the old key in the list for as long as a digest signed with it
  is kept (SGN-11.2, `keep.activity`, CFG-6.1).

Each of these commands makes an Ed25519 key, the first as a PEM block and the second as
hexadecimal digits. The first line keeps the new files from everybody else until they have their
[owner and mode](#secrets):

```sh
umask 077
openssl genpkey -algorithm ed25519 -out /etc/ceyx/signing.pem
openssl rand -hex 32 > /etc/ceyx/signing.key
```

### The TLS certificate and key

Ceyx serves HTTP/2 and HTTP/1.1 over TLS (ADM-8.11), so `server.tls_certificate` and
`server.tls_key` are required with the table `server` (CFG-1.9).

- `server.tls_certificate`: a PEM file of at most 64 KiB, with 1 to 10 `CERTIFICATE` blocks
  (CFG-2.14).
- `server.tls_key`: a PEM file of at most 64 KiB, with exactly one `PRIVATE KEY` block
  (PKCS #8): RSA of 2 048 to 8 192 bits, P-256, P-384 or Ed25519 (CFG-2.14).

### The key of the client

When Ceyx proves itself to the identity provider with a key rather than a secret, the
`client_key` of the issuer entry is a PEM file of at most 64 KiB with exactly one `PRIVATE KEY` block
(PKCS #8): RSA of 2 048 to 8 192 bits, P-256 or Ed25519 (CFG-3.25, SGN-2.12). Register its
public key with the provider.

## 3. The identity provider

Ceyx signs people in with OpenID Connect, as a confidential client of the company's identity
provider (SGN-1.1). The provider is an entry of `identity.issuers`: a table with an `id` of 2 to 64
lower-case letters, digits and `_` that starts with a letter, and the keys below (REL-3.4). Ceyx
trusts only the configured `issuer`, compared by exact text (SGN-1.4), and reads the provider's
addresses and keys from its discovery document (SGN-2.2).

### The client

Register one client for Ceyx at the provider:

- **Kind:** a confidential web client that uses the authorization code flow with PKCE `S256`
  (SGN-1.1, SGN-3.1). When the provider offers pushed authorization requests, Ceyx uses them
  (SGN-3.4).
- **Identifier:** the value of `client_id` (REL-3.4, CFG-3.1 to CFG-3.6).
- **Proof of the client:** exactly one of the two (REL-3.4, CFG-1.9):
  - `client_secret`: the client secret, sent as `client_secret_basic` (SGN-2.3);
  - `client_key`: a private key, sent as `private_key_jwt` (SGN-2.12, CFG-3.25).
- **Signature of the ID token:** one of the algorithms of `algorithms`, from `RS256`,
  `PS256`, `ES256` and `EdDSA` (CFG-3.3, SGN-2.3).
- **Scopes:** allow `openid`, `accipiter:discover` and `accipiter:query` (SGN-5.1, SGN-2.6). Ceyx
  asks for no other: never `groups`, `profile` or `email`.
- **Accipiter:** a provider that gives these scopes only to a request that names Accipiter in
  `resource` (RFC 8707) knows it by the value of `accipiter.resource`, which Ceyx sends when it is an
  absolute URI without a fragment (SGN-5.1).

### The return address

The return address of the first entry of `identity.issuers` is the public address followed by
`/signin/return` (SGN-3.3, REL-5.5). With the configuration above:

```text
https://ceyx.example.com/signin/return
```

The public address is `server.address`; outside development mode it is `https` (ADM-8.3,
CFG-1.9). Every entry after the first has its own return address
([a second identity provider](#a-second-identity-provider)).

### The groups claim

Ceyx gives roles from the groups of a person, never from anything else (SGN-2.1, PRI-7).
Configure the provider to send the groups of each person:

- `groups_claim` of the entry names the claim that holds them (CFG-3.1 to CFG-3.6);
- `groups_from` of the entry says where Ceyx reads it: `id_token`, in the ID token, or `userinfo`,
  from the user information endpoint, which the discovery document must then name (SGN-2.4,
  SGN-3.21).

Ceyx never asks for the scope `groups`, so the provider must send that claim with the scope `openid`
alone (SGN-5.1, SGN-12.7).

`roles.mapping` gives a role, `administrator`, `author` or `reader`, to each group it names
(REL-3.5). The lists `roles.administrators`, `roles.authors` and `roles.readers` do the same
(CFG-3.7, SGN-2.1); a group written in both has every role either gives it, and the highest
applies (REL-3.5, SGN-6.2). A person in no configured group does not get in (PRI-6).

### When a sign-in is refused

The person reads only that they could not sign in, or that they have no access, with the identifier
of their request. The technical log says why, in the line with that `request_id` (SGN-12.1): its
`message` is `sign_in_refused.` and one of these names, and `neighbor_status` and `neighbor_code` are
the status and the error the provider answered, when it answered one. An error that is not a code of
the standards is written `unrecognized` (SGN-12.4).

| Name | What it means | How to correct it |
|---|---|---|
| `no_role` | The claim of the groups arrived, and none of them gives a role | Give one of their groups a role in `roles`, with the `group_prefix` of the entry, or leave them out |
| `no_groups` | The claim of the groups did not arrive, or is not a list of texts | Have the provider send `groups_claim` as a list of texts with the scope `openid`, where `groups_from` says |
| `discovery_failed` | The discovery document of the provider cannot be read or used | Check `issuer`, the network to the provider and `server.trusted_authorities`, then run `ceyx check` |
| `keys_failed` | The signing keys of the provider cannot be read | Open to Ceyx the address `jwks_uri` of the discovery document, then run `ceyx check` |
| `pushed_request_refused` | The provider refused the start of the sign-in | With `invalid_client`, correct `client_id` and the secret or key; with another code, the return address, the scopes or `accipiter.resource` |
| `pushed_request_failed` | The provider did not answer the start of the sign-in, or not as the standard says | Check the network to the address `pushed_authorization_request_endpoint` of the discovery document |
| `provider_error` | The provider sent the person back with an error | With `access_denied` or `login_required`, nothing: the person or the provider said no; with another code, correct the client at the provider |
| `exchange_failed` | The provider did not give the tokens of the sign-in | With `invalid_client`, correct `client_id` and the secret or key; without a status, check the network to the address `token_endpoint` |

Any other name is a check that one answer did not pass, such as `state_expired` for a person who took
more than ten minutes: the person tries again (SGN-3.5, SGN-3.6).

A person can also enter without a scope of Accipiter that the provider did not give. Each one leaves a
line whose whole `message` is one of these (SGN-12.5):

| Name | What it means | How to correct it |
|---|---|---|
| `sign_in_scope_missing.accipiter_discover` | The provider did not give `accipiter:discover` | Allow that scope to the client of Ceyx |
| `sign_in_scope_missing.accipiter_query` | The provider did not give `accipiter:query` | Allow that scope to the client of Ceyx |
| `sign_in_scope_missing.accipiter_background` | The provider did not give `accipiter:background`, which this version does not ask for yet | Allow that scope to the client of Ceyx |

### Refresh tokens

Ceyx renews a session with the refresh grant (SGN-5.3). Allow the client the grant type
`refresh_token`, so that the provider issues a refresh token with the code. How long a session
lasts is set by `session.idle` and `session.longest` (CFG-3.10 to CFG-3.13, SGN-2.10).

### Sign-out addresses

- **After sign-out:** when a person signs out, Ceyx sends the browser to the provider's
  `end_session_endpoint` with `post_logout_redirect_uri` set to the public address followed by
  `/` (SGN-7.1, CON-45.6). Register that address with the client:

  ```text
  https://ceyx.example.com/
  ```

  Set `logout_hint` of the entry to `true` only when the provider accepts the parameter
  `logout_hint` (SGN-2.3).
- **Back-channel sign-out:** to end the sessions of Ceyx when a person signs out at the
  provider, register the back-channel logout address, the public address followed by
  `/backchannel-logout` (SGN-7.2, CON-45.7):

  ```text
  https://ceyx.example.com/backchannel-logout
  ```

### A second identity provider

One installation can sign in the people of up to eight identity providers at the same time, such as
two companies that share it (REL-3.1, REL-5.1). Add one entry to `identity.issuers` for each, after
the first:

```text
[[identity.issuers]]
id = "partner"
name = "Example Partner"
issuer = "https://id.partner.example.com"
client_id = "ceyx"
client_secret = { file = "/etc/ceyx/partner-client-secret" }
group_prefix = "partner/"

[roles.mapping]
"partner/analysts" = "author"
"partner/everyone" = "reader"
```

- **Its return address** is the public address followed by `/signin/return/` and the `id` of the
  entry (REL-5.5). Register it, and only it, with the client of that provider:

  ```text
  https://ceyx.example.com/signin/return/partner
  ```

  Add new entries after those you have, and keep the first one first: then no address already
  registered changes (REL-5.5). The addresses after sign-out and of the back-channel sign-out are
  the same for every provider.
- **Its name** is what people read when they choose where to sign in; without `name` it is the host
  of `issuer` (REL-3.4, REL-5.8).
- **Its groups.** Each provider chooses the names of the groups it sends. If the administrators of the
  second provider must not give roles in your installation by naming a group as one of yours, set
  `group_prefix`: it is written before every group of that provider, before any role is worked out
  (REL-5.3). With the entry above, a group `admins` of the partner is `partner/admins`, and gives
  nothing until `roles` names it so. Write the prefix also in the groups of `roles` that are meant
  for its people. An entry without a prefix can bring a group of any name, those that start with the
  prefix of another included: leave it out only for a provider you trust with every role.
- **Its people** are other people, even with the name, the e-mail or the `sub` of somebody at another
  provider: each has their own roles, preferences and personal folder (REL-5.2).

A provider that does not answer changes nothing for the people of the others (REL-5.1). `ceyx check`
fails when any provider fails, and says which; `ceyx serve` writes the same lines and starts when at
least one passed and the others are only unavailable, and reads those again until they answer
(REL-5.7). Health shows the state of each (REL-5.8). When you take an entry away and restart, the
sessions of its people end at their next use (REL-5.6).

## 4. Accipiter

Ceyx reads every figure from Accipiter, as the person who looks at it. From 0.5.0 the server needs it
to show a dashboard.

| Key | What to write | Rule |
|---|---|---|
| `accipiter.address` | The `https` address where the servers of Ceyx reach it | CFG-4.1 |
| `accipiter.resource` | The identifier the access tokens name in `aud`; left out, it is the address | CFG-4.2, SGN-5.2 |
| `accipiter.version` | The version installed. `ceyx check` refuses one this Ceyx was not tested with | CFG-4.3, ADM-4.1 |
| `accipiter.invalid_token_brake` | The refused tokens in 60 seconds after which no new one is sent, 10 by default | CFG-3.18, SGN-5.7 |

This version was tested with Accipiter 0.9.0 (`compatibility.json`, CIN-5.1). Health shows the version it
found, whether it is one of those, and whether Accipiter is reachable now (ADM-3.12).

- **Ready.** A server is "not ready" until Accipiter answered it once, and becomes ready by itself
  (ADM-6.16). When Accipiter goes down later the server stays ready: the library still answers, and Health
  says which neighbor is down (ADM-4.3). Without `accipiter.address` the server is ready, and no
  dashboard opens.
- **The access token.** It names `accipiter.resource` in `aud` and lives at most one hour (SGN-5.2). A
  person whose token does not enters without data, and the technical log has the reason:
  `accipiter_token_refused.audience`, `.expired`, `.too_long`, `.not_readable` or `.by_accipiter`.
- **The limits of each person.** Give each person, in the lane of screens, at least 600 requests per minute
  and 16 at once (ADM-9.1): Ceyx keeps the queries of a person inside the limits it reads from their
  capabilities (PRF-6.15), so smaller ones make a large dashboard slower and never make it fail.
- **The wait of a lane.** Keep `queue_wait_seconds` at 10 or less. Ceyx waits for a result the time limit of
  the lane, plus 10 seconds of queue, plus 5 (PRF-4.4): with a longer queue it gives up on a query that
  Accipiter would still answer.

## 5. The proxy

Ceyx can face the browsers itself, or sit behind a proxy (ADM-8.3). In both cases the rules
below hold.

### HTTPS

- Ceyx serves TLS 1.3; TLS 1.2 only with `server.tls_1_2` set to `true` (ADM-8.3, CFG-2.1 to
  CFG-2.4, CFG-2.10 to CFG-2.13).
- Ceyx serves TLS even behind a proxy (ADM-8.11): the proxy connects to Ceyx over HTTPS, at
  `server.listen_address` and `server.listen_port` (REL-3.1), and trusts its certificate.
- Outside development mode, Ceyx refuses to start with a public address that is not `https`
  (ADM-8.3, CFG-1.9).

### HTTP/2

Between the browser and Ceyx, or the proxy in front of it, HTTP/2 is required (ADM-8.11). Turn
HTTP/2 on in the proxy for the browsers. With HTTP/1.1, the application shows "This connection
is too old for Ceyx" and opens no dashboard (ADM-8.11). Ceyx itself serves HTTP/2 and HTTP/1.1
over TLS (ADM-8.11).

### Event streams without buffering

The application receives events through event streams (CON-14): `GET /api/v1/events`, and
`GET /program/v1/events` for programs. A proxy must pass them without buffering (ADM-8.11):

- forward each part of an answer of type `text/event-stream` to the browser as soon as it
  arrives: turn response buffering off for these answers, or for these two paths;
- never compress an event stream (ADM-8.12), and never cache it: Ceyx sends it with
  `Cache-Control: no-store` (CON-33.6);
- keep the connection open for as long as the stream lasts: set the proxy's read timeout for
  these paths so that it does not end a stream Ceyx keeps open.

### Trusted addresses

When Ceyx sits behind a proxy, list the proxies it trusts for the client's address in
`server.trusted_proxies`, at most 32 networks (CFG-2.3, ADM-8.3).

- Only when the peer is a trusted proxy does Ceyx read `X-Forwarded-For`, from right to left,
  skipping each trusted proxy; the first hop that is not one is the client's address (ADM-8.3).
- No other header, `Forwarded` or `X-Real-IP`, is ever read (ADM-8.3).
- Configure the proxy to append the address of its peer to `X-Forwarded-For`.

### Health checks

`GET /healthz` answers when the process is alive and `GET /readyz` when the server is ready,
the identity keys of at least one provider loaded included; neither needs a sign-in (ADM-6.1). A proxy that balances
several servers sends traffic only to a server whose `/readyz` answers 200 (ADM-6.1).

## 6. Checking the installation

`ceyx check` validates a configuration without starting, one line per check and the detail
only of what fails (ADM-2.3). From 0.2.0 it also reaches the issuer and checks its discovery
document (`identity.discovery`, SGN-2.2, SGN-2.12), that of every entry (REL-5.7). From 0.5.0 it
also compares `accipiter.version`, when the file writes it, with the versions of Accipiter this Ceyx
was tested with (`accipiter.version`, CIN-5.1), and asks Accipiter whether it is ready
(`accipiter.ready`, ADM-2.3). A server starts with Accipiter down (ADM-7.13). Run `ceyx check` after
each change of the configuration, then start the server with `ceyx serve` (ADM-7.13).

### Upgrading from 0.3.0

Write the configuration of 0.4.0 of each server before its upgrade
([from a configuration of 0.3.0](#from-a-configuration-of-030)): neither version starts with the
file of the other (REL-3.9). Servers of 0.3.0 and of 0.4.0 may serve one store at once while they
are replaced one by one (STO-11.7). Run `ceyx storage clean` and `ceyx storage check --repair`
only after the last server of 0.3.0 stopped (ADM-7.16, ADM-7.9).

## 7. Verifying the files of a release

From 0.4.0, every file of a release that is installed has its signature beside it:
`<file>.sigstore.json`, a Sigstore bundle that says that the release workflow of this repository
made that file, for the tag of that version (REL-1.5). Verify a file before you unpack or run it.
In the commands below, `<version>` is the version without `v`.

### One file, by its signature

With the program `gh` of the code host, in the folder that holds the file and its bundle:

```sh
gh attestation verify ceyx-<version>-linux-x86-64.tar.gz \
  --bundle ceyx-<version>-linux-x86-64.tar.gz.sigstore.json \
  --repo eribertocz/ceyx \
  --cert-identity https://github.com/eribertocz/ceyx/.github/workflows/release.yml@refs/tags/v<version>
```

It ends with exit code 0 only when the file is, byte for byte, the one that workflow signed for that
tag. The same command verifies any other signed file: the archive of another platform, a bill of
materials, the image, the release sheet or the checksums.

### Every file, by the checksums

`ceyx-<version>-sha256sums.txt` holds the SHA-256 of every other file of the release but the bundles
(REL-1.1). Verify its signature with the command above; then, in the folder of the files:

```sh
sha256sum --check --ignore-missing ceyx-<version>-sha256sums.txt
```

On macOS the command is `shasum -a 256 --check --ignore-missing`.

### The whole release

`ornis-delivery check <folder>` verifies a folder with every file of the release, each signature
included, and reads nothing from the network. It is the check the release itself passes before it is
published (REL-1.8).

### The container image

The image is `ghcr.io/eribertocz/ceyx:<version>`, and that is its only tag (REL-1.6). The release
sheet, `ceyx-<version>-release.json`, gives the digest of its manifest as `image_digest`. Verify the
signature of the sheet, then pull the image by that digest, which nobody can change afterwards:

```sh
podman pull ghcr.io/eribertocz/ceyx@sha256:<digest>
```

The file `ceyx-<version>-linux-x86-64.oci.tar` is the same image, for an installation without access
to the registry. The program inside, `/ceyx`, is byte for byte that of the archive of
`linux-x86-64`.

### What is inside

The archive holds, with the program, the file `NOTICES`: every component the program contains, with
its version, its license and the text of that license (REL-1.3). The bill of materials
`ceyx-<version>-<platform>.cdx.json` lists the same components for a tool to read (REL-1.4).

## 8. Running Ceyx as a service

A service manager starts `ceyx serve --config <file>` and watches the process. `ceyx version`
prints the version of the program (REL-4.1).

### What it can write

Ceyx writes in `storage.folder` and in no other place, temporary folders included (REL-4.8). Give
the user that runs it that folder alone, and make the rest read only.

The variables the configuration names go in a file of their own, `/etc/ceyx/ceyx.env`, each value
between single quotes:

```text
CEYX_CLIENT_SECRET='<the client secret>'
CEYX_SESSION_KEY='<64 lowercase hexadecimal digits>'
```

The service manager reads it before it starts the server, so nobody but `root` needs to:

```sh
chown root:root /etc/ceyx/ceyx.env && chmod 600 /etc/ceyx/ceyx.env
```

With `systemd`:

```ini
[Unit]
Description=Ceyx
After=network-online.target
Wants=network-online.target

[Service]
EnvironmentFile=/etc/ceyx/ceyx.env
ExecStart=/opt/ceyx/ceyx serve --config /etc/ceyx/ceyx.toml
User=ceyx
Restart=on-failure
TimeoutStopSec=60
ProtectSystem=strict
ProtectHome=true
PrivateTmp=true
ReadWritePaths=/srv/ceyx
NoNewPrivileges=true

[Install]
WantedBy=multi-user.target
```

`ceyx backup` writes one file more, where you ask for it ([Backups](#9-backups)).

### Whether it is ready

`ceyx probe --config <file>` asks the server that runs on this machine with the same configuration
whether it is ready. It prints `passed` and ends with 0, or `failed` and 1, within 5 seconds and
without saying why (REL-4.2). It reads only where the server listens, and no secret, so a monitor
can run it as another user. From another machine, ask `GET /readyz` (ADM-6.1).

### Stopping

Send `SIGTERM` or `SIGINT`; on Windows, Ctrl-C or Ctrl-Break (ADM-7.14). The server answers "not
ready", gives the requests in course `server.drain`, 30 seconds by default, to finish, ends the open
event streams, whose browsers go to another server (ADM-8.6, CON-33.4), and ends with exit code 0
within 60 seconds, even when the store no longer answers (REL-4.5).

Make the service manager wait those 60 seconds before it kills the process (`TimeoutStopSec` above).
When you raise `server.drain`, raise that wait by as much: with `server.drain = "90s"`, 120 seconds
(REL-4.5).

### Exit codes

Every command ends with 0 when every step passed, 1 when a check or a step failed, and 2 when it
could not run: its arguments, its configuration or a secret (ADM-7.2).

### The technical log

`ceyx serve` writes to standard output only, one JSON object in each line and nothing else
(REL-4.7). Each line has `timestamp` (UTC), `level` (`error`, `warn` or `info`) and `message`, and some
have `request_id`, `code`, `place`, `neighbor_code` and `neighbor_status` (REL-4.6):

```json
{"timestamp":"2026-12-10T09:00:00.000Z","level":"info","message":"ok server.listen"}
{"timestamp":"2026-12-10T09:02:11.480Z","level":"warn","message":"feed_not_followed","code":"CYX_STO_CORRUPT","place":"feeds/01938f2a-0000-7000-8000-0000000000aa/000000000/000000000007"}
{"timestamp":"2026-12-10T18:00:00.000Z","level":"info","message":"passed"}
```

The steps of the start and the last line, `passed`, `failed` or `not run`, are such lines too. When
`observability.logs` names an OTLP destination, the records go there, and only the steps of the start
and the last line stay on standard output (REL-4.7, ADM-6.8). The other commands print plain text
(ADM-7.6).

In 0.3.0 those lines were plain text, such as `ok storage.proof`. A script that read them reads one
JSON object in each line from 0.4.0 on, with that text in `message` (REL-4.6, REL-4.7).

`feed_not_followed` says that one stored object is damaged. The server goes on: it stays ready, and
reads sessions, folders and access from storage at each request, which is slower, so that nobody
keeps an access that ended (STO-5.17). Health names the same object. With every server stopped, run
`ceyx storage check`, and then with `--repair --confirm` (ADM-7.9).

### Metrics and traces

Ceyx sends its metrics, its traces and, if you want, its log to a receiver of OpenTelemetry, over
OTLP with protobuf bodies. Name a destination for each one you want; nothing is sent without it
(ADM-6.8):

```text
[observability]
logs = "https://collector.example.com:4318"
metrics = "https://collector.example.com:4318"
traces = "https://collector.example.com:4318"
```

| Key | What the destination receives | Path | When |
|---|---|---|---|
| `observability.logs` | Each record of the technical log | `/v1/logs` | Every 5 seconds, or at 512 records |
| `observability.metrics` | Every metric below, with its value since the start | `/v1/metrics` | Every 60 seconds |
| `observability.traces` | One span for each request, and one under it for each call to the store made for it | `/v1/traces` | Every 5 seconds, or at 512 spans |

What still waits when the server stops is sent then (ADM-6.12). Every call carries the attributes
`service.name`, always `ceyx`, and `service.version`, and no other (ADM-6.13). Nothing sent holds a
token, a password, an address, the name of a person, of a folder or of a dashboard, or a value
(ADM-6.3).

A destination that is slow or does not answer never delays a request. What does not fit in its queue
of 2 048, or was in a call that failed, is lost, and `ceyx_telemetry_dropped_total` counts it
(ADM-6.10).

| Metric | What it tells |
|---|---|
| `ceyx_requests_total`, `ceyx_request_duration_seconds`, `ceyx_requests_in_progress` | The requests, their time and those being answered |
| `ceyx_requests_over_limit_total` | The requests refused because a person sent too many in a minute |
| `ceyx_refusals_without_session_total` | The requests refused because nobody had signed in |
| `ceyx_sign_ins_total`, `ceyx_sessions_open` | The sign-ins, with those that failed, and the sessions open |
| `ceyx_storage_requests_total`, `ceyx_storage_request_duration_seconds` | The calls to the store, their time and those it did not answer |
| `ceyx_storage_conflicts_total`, `ceyx_storage_void_steps_total` | Two writers that met at one step, and the steps written to settle an act that stopped halfway |
| `ceyx_feeds_round_age_seconds` | How long ago this server last read what the others wrote: over 10 it is not ready |
| `ceyx_index_entries`, `ceyx_index_memory_bytes` | The entries of the index and the memory it takes |
| `ceyx_servers_alive` | The servers this one knows alive, itself included |
| `ceyx_activity_records_total`, `ceyx_activity_days_closed_total` | The records of the activity log and the days closed |
| `ceyx_maintenance_turns_total`, `ceyx_maintenance_turn_duration_seconds` | The turns of maintenance this server took, or failed, and their time |
| `ceyx_imports_total` | The imports, with those refused |
| `ceyx_telemetry_dropped_total` | The records, spans and calls of metrics that were lost |

The name of a span is the route, as in the label `route`. Its attribute `ceyx.request_id` is the
identifier that every error shows the person and that the technical log names, so one leads to the
other (ADM-6.15).

## 9. Backups

`ceyx backup --config <file> --to <folder>` writes `ceyx-backup.zip` into a folder that exists; with
`--archive <file>` you choose the file (REL-4.3). It runs while the servers serve (STO-11.4), and
never writes over a file: a second backup into the same folder is refused with
`CYX_STO_ARCHIVE_EXISTS`, so give each backup a folder of its own.

`ceyx backup` reads the same configuration as the server, so it needs the same variables. From a
shell of `root`, with the file of variables of the [service](#8-running-ceyx-as-a-service) and as the
user that runs Ceyx:

```sh
set -a; . /etc/ceyx/ceyx.env; set +a
folder=/backup/ceyx/$(date -u +%F)
mkdir -p "$folder" && chown ceyx:ceyx "$folder"
runuser -u ceyx -- /opt/ceyx/ceyx backup --config /etc/ceyx/ceyx.toml --to "$folder"
/opt/ceyx/ceyx backup verify --from "$folder"
```

- **What it holds:** what Ceyx stores, but no session and no secret (STO-11.4). Keep the
  configuration and its secrets apart: without them a restored store does not start, and without the
  old keys of `keys.signing` the days they signed no longer verify (SGN-11.2).
- **Checking a copy:** `ceyx backup verify --from <folder>` needs no configuration, no store and no
  network, so any machine can check a copy where it is kept (REL-4.4). It ends with 1 when anything in
  the file changed.
- **Restoring:** `ceyx restore --config <file> --from <folder> --confirm` verifies the whole archive
  first and writes only into an empty store (STO-11.10). Without `--confirm` it shows what it would do
  and writes nothing (ADM-7.4).
- A backup made on one platform is restored on any other (STO-11.16).
