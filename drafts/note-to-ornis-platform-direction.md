# Note to Ornis: long-term direction of the platform

- **From:** the specification author of Ceyx, at the maintainer's request.
- **Date:** 2026-12-08.
- **Status:** a note to keep in mind. It is not a decision, it changes no roadmap and it asks for
  no work now. Only the maintainer decides what becomes part of the platform.
- **Limits of this note:** its author has read the specifications of Accipiter and Menura and
  writes that of Ceyx. It has not read the Ornis master document, nor the specifications of
  Mergus and Nucifraga. Rule numbers of the master document (R4, R6) are cited as the maintainer
  gave them and MUST be checked there.

## 1. The direction
Today Ornis is analytical: it prepares data, defines metrics, answers governed queries, shows
them and reasons about them. The maintainer wants Ornis, in the future, to also be
**operational**:

> Data becomes knowledge, knowledge becomes decisions, and decisions become verifiable actions,
> through independent components, open standards and public, versioned contracts.

The five products stay as they are: specialized, independent, joined only by public contracts.
The direction adds capabilities; it rebuilds nothing.

## 2. What is missing today
| Capability | What it is | Today |
|---|---|---|
| Business ontology | A formal picture of the business: entities (customer, invoice, asset) with stable identity, typed properties, relations, events, states and history, apart from how the data is stored | Missing |
| Decisions | Evaluating alternatives: rules, predictions, optimization, scenarios kept apart from real data | Missing (scenario parameters are planned in Menura) |
| Actions | Governed changes in operational systems: proposal, validation, authorization, execution through the system's own interface, confirmation, audit | Missing |
| Operational applications | Screens to work on the business: forms, tasks, approvals | Missing |
| Feedback | Measuring the effect of a decision once its action is done | Missing |

## 3. Who would own what
| Product | Keeps | Could grow toward | Never becomes |
|---|---|---|---|
| Mergus | Preparing and publishing trusted data | Change capture, events, temporal history, data prepared per entity | The owner of what an entity means; a writer into operational systems |
| Menura | Pure, deterministic compilation of analytical meaning | Stable references to entities, richer time, composition of models, scenario parameters | A graph engine, an action system, an object store |
| Accipiter | The governed door for analytical queries, with receipts | Entity context, scenario context, wider evidence | A service that controls every other component; a writer |
| Ceyx | The screen: dashboards, exploration, receipts | Screens for entities, for comparing scenarios, and for operational work (forms, tasks, approvals) | An executor of actions: it shows a proposal and hands the order to the action service |
| Nucifraga | Reasoning with the person's identity and permissions | Investigating, detecting, simulating, recommending, proposing actions, following their results | An authority that invents metrics, widens permissions or approves its own actions |
| New: ontology | — | Entities, relations, events, states, constraints, history, mapping to physical data; it references Menura's metrics, never duplicates them | — |
| New: decisions | — | Rules, predictions, optimization and simulation, using existing engines | An engine written from zero |
| New: actions | — | The life of an action: proposed, validated, authorized, executed, confirmed, audited; idempotent, safe under concurrency, permissions checked again at execution | A direct writer into transactional tables or into the published data |

Whether the three new capabilities are new products, and when, is the maintainer's decision.
Their boundaries should be defined before their packaging.

## 4. What to keep true from now on, at no extra cost
These cost nothing today and keep the way open:
1. Stable, versioned identifiers for every semantic object.
2. References between independent models, never copied definitions.
3. Contracts that can be extended for provenance, time and context.
4. One identity that works across every product.
5. Strict separation of queries and commands: reading never writes.
6. Compatibility between product versions that is checked, not assumed.

## 5. Platform rules that would have to evolve, explicitly
- The rules that reserve the delivery of business data to Accipiter (cited as R4 and R6). If an
  ontology service one day delivers business objects, the rule is widened by a contract that is
  just as governed; no side path around security is ever allowed.
- "Ceyx depends only on Accipiter" rests on those rules; it would be widened with them, by the
  maintainer, never by Ceyx alone.
- The operational system (for example an ERP) stays the source of truth for operations.

## 6. Open standards to evaluate when the time comes
Chosen one by one, never imposed on every component: RDF, OWL and SHACL (ontology and its
validation), PROV-O (provenance), DMN (decisions), BPMN (processes), CloudEvents (events),
Apache Arrow (tabular exchange), OpenAPI and JSON Schema (contracts), MCP (agents), OAuth and
OpenID Connect (identity), OpenTelemetry (observability). An ontology does not require a graph
database: logical meaning and physical storage stay separate.

## 7. Order
1. Analytical core: Menura, Mergus, Accipiter. The current priority.
2. Ceyx and Nucifraga.
3. Ontology.
4. Decisions.
5. Actions and operational applications, with feedback.

Nothing of steps 3 to 5 is to be built, or designed in detail, before its turn.

## 8. Where Ceyx stands
- Ceyx 1.0 already holds the principles of section 4: Menura's stable identifiers, a public and
  versioned dashboard definition, read-only behavior, the same identity provider as Accipiter,
  a signed receipt for every number, and a door for programs so that an assistant can build what
  a person can build.
- Ceyx 1.0 needs nothing from this direction and nothing in it waits for it.
- When the ontology, decisions and actions exist, Ceyx adds screens for them. Ceyx never
  executes an action itself.

## 9. Decisions that belong to the maintainer
1. Whether this direction is recorded in the Ornis master document, and in which words.
2. Whether ontology, decisions and actions become products, and in which order.
3. How the rules on the delivery of business data are widened when the ontology exists.
