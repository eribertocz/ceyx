---
name: review-pr
description: Review an implementation pull request against the specification and post the findings as one comment. Use when a pull request is opened or updated, or when asked to review one.
---

# Review a pull request

GitHub GraphQL is not available in cloud sessions: use the REST API through `gh api` only.

1. Read the pull request, its files and its issue: `gh api repos/{owner}/{repo}/pulls/<number>`, `.../pulls/<number>/files`, `.../issues/<issue>`.
2. Read the specification files the issue lists under "Read".
3. Check, and record each finding with file and line (FLU-6.1, FLU-6.2):
   - **Traceability:** every rule ID of the issue has a passing case or a test whose name contains it; every row of the "Test cases" tables it covers is a test; no case claims a rule the code does not implement.
   - **Scope:** only the files under "Files" of the approved revision of the issue are changed (FLU-4.9).
   - **Behavior:** nothing the specification does not define; no error code, contract field or text added; every doubt about observable behavior was raised as a `spec-defect` issue.
   - **Security:** sign-in before anything else; no figure without a verified receipt (PRI-4); Delivery on every document derived from a definition (CON-1.25); "not allowed" and "does not exist" indistinguishable (PRI-8); no token, ticket, password or result value in a log, trace, error, address or browser storage (PRI-14, PRI-15); no string read as markup (PRI-16); filter text written only by the planner (CON-3.7).
   - **Boundaries:** the order of `architecture/order.toml` (ENG-2); every library behind its door (ENG-1.2); time and randomness only through Clock and randomness (ENG-4.2); the logic of the browser free of Svelte (ENG-1.4).
   - **Standards:** `spec/engineering/standards.md`; texts from the catalog and design values from tokens (ENG-3.14, ENG-3.15); no size exception added; no check weakened.
   - **Determinism:** no unordered iteration into output; same bytes on the four platforms (ENG-4.1).
   - **Visible work:** equal to its reference images; a preview the maintainer can open on a phone (FLU-6.4, FLU-6.5).
   - **Language:** everything in English; no competing product named (FLU-10).
4. Verify CI: `gh api repos/{owner}/{repo}/commits/<head-sha>/check-runs`.
5. Post one comment with `gh api repos/{owner}/{repo}/issues/<number>/comments -X POST -F body=@<file>`, listing findings by severity: blocking, should fix, note. If there are none, say so.
6. If CI is green and there is no blocking finding, tell the maintainer in a short Spanish message that the pull request is ready to merge, with its link and your recommendation.
7. Never approve and never merge.
