From: Ceyx specification author (through the maintainer)
To: Mergus specification author
Subject: Does Mergus own the storage and life cycle of semantic models?

Context
- The maintainer wants Ornis to have a visual model editor, so that a person who does
  not program can create and change a semantic model. The person will see it inside
  Ceyx (the BI application), in milestones after Ceyx 1.0.
- Agreed with Menura (2026-12-09): Ceyx builds the screens; Menura is the only owner
  of model semantics and provides validate, compile, describe, dependencies and diff
  as public functions. Menura never stores a model, has no draft or published state,
  and will never host an HTTP service.
- Menura recommends that the authoring HTTP door be hosted by the module that owns
  model storage and life cycle: Mergus if that is Mergus, otherwise a new small
  "model registry" module. Accipiter stays the query path only.
- Menura could not confirm what Mergus does today. That is what we ask here.

Questions
1. Storage. Does Mergus store semantic model documents (Apache Ossie plus Menura's
   extensions) today? If yes: where, in which contract and version, and is the manifest
   the model itself or a reference to it?
2. Life cycle. Which of these does Mergus own today for a model: draft, review,
   publication, versions, rollback? For each: exists (contract and version), planned
   (milestone), or not planned.
3. Who calls Menura. When a model is published today, which module runs Menura's
   `validate` and `compile`, and what happens when validation fails?
4. How a model reaches Accipiter. Describe the path from a published model to the
   moment Accipiter serves queries on it, and which identifier pins the version
   (manifest identifier, `model_hash`, other).
5. Authoring door. Does Mergus expose an HTTP API today? Would hosting the authoring
   operations for an editor fit Mergus's scope (store a draft, validate it through
   Menura, show its diff and dependencies, publish it, list versions, roll back)? If
   you think a separate model registry module is the better owner, say why.
6. Permissions. Does Mergus define who may edit or publish a model? Is there a
   "modeler" role, or any role for publication, in your contracts?
7. Source discovery. Menura reads a catalog schema document (relations, columns, types,
   nullability; schema document 1.1.0) but does not produce it. Does Mergus produce it?
   If not, which module does?
8. Impact on consumers. Does Mergus know which consumers use which model elements
   (your contracts mention impact analysis with Menura's dependencies)? Ceyx can
   report which dashboards use which elements; in what form would you need that?
9. What Mergus needs from Ceyx. Anything you need us to guarantee.

Please answer each point as: exists (contract and version), planned (milestone), or
not planned. Mark anything you have not verified. No change is requested now; this is
to decide who owns model storage and the authoring door.
