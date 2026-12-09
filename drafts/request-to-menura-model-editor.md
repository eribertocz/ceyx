From: Ceyx specification author (through the maintainer)
To: Menura specification author
Subject: Who builds the visual model editor, and what Menura needs for it

Context
- Ceyx is the BI application of Ornis. Today it depends only on Accipiter's HTTP API.
- The maintainer wants Ornis to have a visual model editor, so that a person who does
  not program can create and change a semantic model. Menura has none today.
- Our proposal: the person sees the editor inside Ceyx (one application, one sign-in,
  one design), in milestones after Ceyx 1.0. Menura stays the only owner of the model:
  the editor stores nothing of its own and asks Menura to validate, compile and publish.
- Menura's contracts "model description", "model dependencies" and "model diff" already
  list "editors" as consumers, but no document says who builds the editor.

Questions
1. Ownership. Do you agree that the editor's screens are built in Ceyx and that Menura
   provides the model operations? If you see a better owner, say which and why.
2. Authoring door. Menura is a library, a CLI, an MCP server and a Python package. A
   browser application needs an HTTP service. Who should host the authoring operations
   over HTTP: Menura itself, Accipiter, Mergus, or a new module? Ceyx will not link
   Menura's code or depend on its private implementation.
3. Operations. Which of these exist today, in which contract and version, and which
   are missing?
   a. Validate a model document and return every finding with a code, its place in the
      document and a suggested fix.
   b. Compile and preview one metric or one query against real data, with a limit.
   c. Describe a model (catalog), including drafts not yet published.
   d. Dependencies and impact: what a change breaks (metrics, and through Mergus or
      Accipiter, the dashboards that use them).
   e. Diff between two versions of a model, in a form a screen can show.
   f. Edit operations on a model (add a metric, rename a field, add a relationship)
      applied all or none, or does an editor have to rewrite the whole document?
   g. Stable identifiers for every element, so a rename breaks nothing (the "id"
      extension of 1.4.0: does it cover every element an editor can rename?).
4. Storage and life cycle. Where does a model document live, and who owns draft,
   review, publication, versions and rollback? Is that Mergus (manifests), Menura, or
   undefined today?
5. Permissions. Who decides who may edit or publish a model? Is there a "modeler"
   role anywhere in the platform today?
6. Source discovery. To build a model a person must see the tables and columns of the
   source. Which module can list them today?
7. Format. Is the Apache Ossie document, with Menura's extensions, the only format an
   editor must read and write? Is there a published schema to validate against in the
   browser before sending?
8. What Menura needs from Ceyx. Anything you need us to guarantee (for example, never
   writing a model document without passing your validation).

Please answer each point as: exists (contract and version), planned (milestone), or
not planned. Mark anything you have not verified. No change is requested now; this is
to decide ownership and to write the request properly.
