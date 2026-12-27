# 13. Storage (continued): the store

Part of the storage chapter. The model (objects, steps, feeds, index, drafts, sessions) is in
[`storage.md`](storage.md), with the test cases of this file; the upkeep is in
[`storage-upkeep.md`](storage-upkeep.md). This file says what Ceyx needs from the store and how
it talks to each kind: the local folder and S3-compatible object storage, with its credentials.

## STO-4 What Ceyx needs from the store

- **STO-4.1.** A "create" that fails when the object exists, and a read by name that shows a
  write as soon as it has answered and answers "absent" for a name never written. Object stores
  without both are not supported. A list need not be current: Ceyx lists only to start without
  a snapshot (STO-5.16), to clean (STO-9), to check and to copy (STO-11), and each of those
  confirms by reading (STO-3.5).
- **STO-4.2.** At start, and every hour, Ceyx proves it: it creates a test object twice (the
  second must answer "exists"), reads it, reads a name never written (must be absent), and
  measures the clock (STO-4.5). If the proof fails at start, Ceyx does not start
  (`CYX_STO_NOT_SUPPORTED`). If it fails later, the server goes read-only (ADM-6.6). A store
  that gives no clear answer (STO-4.12) or none decides nothing: the proof ends with
  `CYX_STO_UNAVAILABLE`, which stops a start, and leaves a running server in the mode it is in;
  it is made again after one minute, until one decides.
- **STO-4.3.** A local folder serves one `ceyx serve` (8.9). It takes a lock on the folder and a
  second one is refused with `CYX_STO_FOLDER_IN_USE`. The other commands (ADM-7.1) may run
  beside it: they read, and write, as any server does.
- **STO-4.4.** The stores tested in CI are named in the installation guide (ADM-9.1); another
  store is the installer's risk until it passes STO-4.2 and STO-12.
- **STO-4.5.** **Clocks.** Ceyx compares its clock with the `Date` header of the store's answers
  at start, in every proof and in `ceyx check`. Above 5 seconds of difference it does not start,
  or goes read-only, with `CYX_STO_CLOCK_SKEW`. Health shows the difference. A local folder
  needs no such check.
- **STO-4.6.** On object storage, "create" is a PUT with the header `If-None-Match: *`. Status
  412 means "exists". Status 409, a 5xx and a time-out have no clear answer (STO-3.8). Time-outs
  are those of PRF-4; repeats follow PRF-5, with a growing pause and a random part taken from
  the ports.
- **STO-4.7.** The storage client reads its credentials from one of three sources, named in the
  configuration (ADM-2.2): static keys from a file or the environment; a web identity token
  file; the role endpoint of the instance or the container. Temporary credentials are renewed
  before they expire. The configuration also names the endpoint, the region, and path-style or
  virtual-host addressing. A credential that cannot be obtained is `CYX_STO_UNAVAILABLE`.
- **STO-4.8.** Lists use `ListObjectsV2` only, read page by page to the end with a reader for
  that one XML answer written inside the storage module. A list cut short is an error, never a
  shorter answer.
- **STO-4.9.** On a local folder, "create" is: make the directories of the name that are
  missing, each flushed with its parent; write the bytes under a temporary name, flush them to
  disk, hard-link the temporary name to the final name (which fails if it exists), flush the
  directory, remove the temporary name. Temporary names left by a stop are removed at start. A
  file under a final name is therefore always whole. When the link succeeded and a later step
  fails, the create has no clear answer (STO-3.8); a failure before the link answers
  `CYX_STO_UNAVAILABLE`. When `/proc/self/mountinfo` cannot be read, or the operating system
  refuses the lock for a reason other than another holder, the folder is refused with
  `CYX_STO_FOLDER_UNSUPPORTED`.
- **STO-4.10.** A folder on a file system without hard links, or on a network share, is refused
  at start with `CYX_STO_FOLDER_UNSUPPORTED`. Before the lock, the folder is tried: a test object
  is created by the steps of STO-4.9 and linked once more under a second name; a failure refuses
  the folder. A network share is told by what the platform gives without a library beyond the
  standard one: on Linux, the type of the mount that holds the folder, read from
  `/proc/self/mountinfo`, is one of `nfs`, `nfs4`, `cifs`, `smb3`, `smbfs`, `9p`, `afs`, `ceph`,
  `glusterfs`, `lustre` or `fuse.sshfs`; on Windows, the canonical path of the folder is a UNC
  path (`\\?\UNC\`). macOS gives no such answer without a library: there the installation guide
  (ADM-9.1) asks for a local disk, and only the trial applies.
- **STO-4.11.** **Names.** An object name is 1 to 512 characters of `a`–`z`, `0`–`9`, `-`, `_`,
  `.` and `/`, in segments separated by `/`: no segment is empty, and none starts with `.`. A
  name outside that form is a defect of the caller (`CYX_INTERNAL`). On a local folder, the
  object `a/b/c` is the file `c` in the directories `a/b` under the folder, made when needed;
  the temporary name of STO-4.9 is, in the same directory, `.` followed by the last segment,
  `.`, 32 lowercase hexadecimal characters of the randomness port, and `.tmp`; the lock of STO-4.3
  is an exclusive lock of the operating system on the file `.ceyx-lock` at the folder's root,
  held for the life of `ceyx serve`. Because no segment of a name starts with `.`, neither
  collides with an object, and a list never shows them. No object name is another name followed
  by `/` and more: a name is never the directory of another. On a local folder, a create or a
  read whose name is a directory, or whose directories hold a file, is a defect of the caller
  (`CYX_INTERNAL`). On Windows the directory is not
  flushed (step 4 of STO-4.9): the standard library cannot open a directory there, and NTFS
  journals the link.
- **STO-4.12.** **Answers of the store.** On object storage: a read answered 404 is "absent"; a
  create answered 412 is "exists"; 409, a 5xx, a failure or an expired limit of a create is
  "unclear" (STO-3.8); any other status outside `2xx` of any call is `CYX_STO_UNAVAILABLE`. A
  read accepts at most the size its caller states; a larger object is `CYX_STO_CORRUPT`. That
  maximum bounds an object found (`2xx`); the body of any other answer is read up to the larger
  of that maximum and 64 KiB and never kept, and an answer whose body passes that larger bound,
  whatever its status, is `CYX_STO_CORRUPT`. A create or a delete reads the body of its answer
  up to 64 KiB; a larger one is a failure of the call: "unclear" for a create,
  `CYX_STO_UNAVAILABLE` for a delete. Each object is sent with `Content-Type: application/octet-stream`, and nothing of its body is
  logged (ADM-6.3).
- **STO-4.13.** **Signature.** Every request is signed with Signature Version 4 for the service
  `s3` and the configured region (CFG-5.3), as the AWS documentation states it. The signed
  headers are `host`, `x-amz-content-sha256` (the SHA-256 of the body in lowercase
  hexadecimal; that of no bytes for a request without a body), `x-amz-date`, and, when present,
  `if-none-match`, `range` and `x-amz-security-token`. The time of `x-amz-date` comes from the
  clock port. HMAC-SHA256 and SHA-256 come from the door Crypto.
- **STO-4.14.** **The clock of the store.** The `Date` header of an answer is read in the form
  IMF-fixdate of RFC 9110 (`Sun, 06 Nov 1994 08:49:37 GMT`), and only in it. The difference of
  STO-4.5 is the absolute difference between that instant and the clock port's at the end of
  the call, less the duration of the call on the monotonic clock. An answer of the proof
  without a readable `Date` fails the proof (`CYX_STO_NOT_SUPPORTED`).
- **STO-4.15.** **The proof object** of STO-4.2 is named `proof/` followed by the 32 lowercase
  hexadecimal characters of a new identifier of the port; the name never written is the same
  followed by `-absent`. Its body is the 16 bytes of the identifier.
- **STO-4.16.** **The wait of the storage codes** (ERR-2.2): `retry_after_seconds` is 5 for
  `CYX_STO_UNAVAILABLE`, 2 for `CYX_STO_INDEX_BEHIND`, 60 for `CYX_STO_READ_ONLY` (the store is
  proved again every minute, ADM-6.6), and 60 for the codes that stop a start:
  `CYX_STO_NOT_SUPPORTED`, `CYX_STO_FOLDER_IN_USE`, `CYX_STO_FOLDER_UNSUPPORTED`,
  `CYX_STO_CLOCK_SKEW` and, from 1.0.0, `CYX_STO_LAYOUT_NEWER` (STO-11.2, STO-11.15).
- **STO-4.17.** **Addresses and static keys.** The key of an object is the prefix of CFG-5.2
  followed by `/` and its name, or its name alone without a prefix. Path style addresses it as
  `<endpoint>/<bucket>/<key>`, virtual-host style as `<scheme>://<bucket>.<host of the
  endpoint>/<key>`. The source `environment` of CFG-5.5 reads `AWS_ACCESS_KEY_ID`,
  `AWS_SECRET_ACCESS_KEY` and, when it is set, `AWS_SESSION_TOKEN`; the source `{ file = … }`
  reads a file of two lines, the key identifier and then the secret key, each without spaces,
  one final line end allowed. A key missing or empty is `CYX_STO_UNAVAILABLE` at start. The keys
  are read once, at start, and never logged (ADM-6.3).
- **STO-4.18.** **The answer of a list.** A page is asked with `list-type=2`, `prefix` (the key
  of the prefix asked) and, after the first, `continuation-token`. Its answer is read by the XML
  reader of technology 9.3.2: at most 4 MiB, at most 8 levels deep, no document type
  declaration, no entity but the five predefined ones and numeric character references; any
  other is `CYX_STO_UNAVAILABLE`. It reads `IsTruncated`, `NextContinuationToken` and the `Key`
  of each `Contents`; every other element is skipped with what it holds. A key outside the
  prefix, or whose rest is not a name of STO-4.11, is left out of the list. A page that says it
  is truncated and gives no token, or gives a token already given in the same list, is
  `CYX_STO_UNAVAILABLE`.
- **STO-4.19.** **Temporary credentials.** The sources `web_identity` and `instance` of
  CFG-5.5 each give an access key identifier, a secret key, a session token and an expiry, an
  instant of RFC 3339 in UTC. The session token is sent in the header `x-amz-security-token` of
  every request (STO-4.13). The client holds one set at a time and obtains a new one when it
  holds none or when less than 5 minutes remain before the expiry of the one it holds, by the
  clock port. One attempt runs at a time: a request that needs credentials while one runs waits
  for its end. An attempt is made at most once every 10 seconds, whatever its result. When an
  attempt fails, a request goes on with the set it holds while that set has not expired;
  without an unexpired set, it answers `CYX_STO_UNAVAILABLE`. The first set is obtained at
  start, before the proof (STO-4.2); failing there, the server does not start
  (`CYX_STO_UNAVAILABLE`). An answer is accepted only when its four values are present and not
  empty and its expiry is an instant; anything else is a failed attempt. No value of a set, and
  no token read to obtain one, is logged (ADM-6.3).
- **STO-4.20.** **Web identity.** The source `web_identity` reads three environment variables:
  `AWS_WEB_IDENTITY_TOKEN_FILE` (the path of the token), `AWS_ROLE_ARN`, and, when it is set,
  `AWS_ROLE_SESSION_NAME` (otherwise `ceyx`). One of the first two missing or empty is a failed
  attempt. The token file is read again at each attempt, since it is replaced while the server
  runs; one final line end is removed and an empty token is a failed attempt. An attempt is
  one `POST` to the token service of CFG-5.14, not signed, with the header `Content-Type:
  application/x-www-form-urlencoded` and the body `Action=AssumeRoleWithWebIdentity`,
  `Version=2011-06-15`, `RoleArn`, `RoleSessionName`, `WebIdentityToken` and
  `DurationSeconds=3600`, in this order, joined by `&`, each value percent-encoded except the
  unreserved characters of RFC 3986. A 2xx answer is read, up to 64 KiB, by the XML reader of
  STO-4.18, whose root must be `AssumeRoleWithWebIdentityResponse`; the values are the texts
  of `AccessKeyId`, `SecretAccessKey`, `SessionToken` and `Expiration` inside
  `AssumeRoleWithWebIdentityResult`, `Credentials`, each exactly once; every other element is
  skipped with what it holds. Any other status, or a larger body, is a failed attempt and its
  body is not parsed.
- **STO-4.21.** **Instance role.** The source `instance` asks, in this order of choice:
  1. when `AWS_CONTAINER_CREDENTIALS_RELATIVE_URI` is set: one `GET` of
     `http://169.254.170.2` followed by its value;
  2. otherwise, when `AWS_CONTAINER_CREDENTIALS_FULL_URI` is set: one `GET` of that address,
     whose host must be a loopback address, `169.254.170.2`, `169.254.170.23` or
     `[fd00:ec2::23]`; another host is a failed attempt, with no call;
  3. otherwise the instance metadata service, version 2 only: a `PUT` of
     `http://169.254.169.254/latest/api/token` with the header
     `X-aws-ec2-metadata-token-ttl-seconds: 21600`, whose body is the metadata token; then a
     `GET` of `http://169.254.169.254/latest/meta-data/iam/security-credentials/`, whose first
     line is the role name; then a `GET` of that address followed by the role name. Both `GET`
     carry the header `X-aws-ec2-metadata-token` with the metadata token. A new metadata token is
     asked at each attempt.

  In the first two, the header `Authorization` carries the content of the file named by
  `AWS_CONTAINER_AUTHORIZATION_TOKEN_FILE`, read again at each attempt with one final line end
  removed, or else the value of `AWS_CONTAINER_AUTHORIZATION_TOKEN`; with neither, no
  `Authorization` header is sent. Every answer is read up to 64 KiB; a status other than 2xx
  or a larger body is a failed attempt. The last answer is a JSON object, read by the JSON
  reader of Contracts (technology 9.2); the values are its members `AccessKeyId`,
  `SecretAccessKey`, `Token` and `Expiration`, each a string; every other member is ignored.
  These addresses, and a local test store, are the only ones the server calls without TLS.
