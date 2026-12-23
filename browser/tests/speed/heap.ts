/// <reference lib="esnext.disposable" />
/**
 * The memory a window holds (UXQ-6.2), read from a snapshot of its heap: all of it, and without
 * the code the engine compiled, which grows with use and not with what Ceyx holds.
 */
import type { CDPSession } from "@playwright/test";

/** What a window holds, in bytes. */
export interface Memory {
  /** Everything: the values, the page and the compiled code. */
  readonly whole: number;
  /** Everything but the code the engine compiled. */
  readonly held: number;
}

/** A snapshot of the heap, as far as it is read here: the fields of each node, one after another. */
interface Snapshot {
  /** What the numbers of a node are. */
  readonly snapshot: {
    readonly meta: {
      readonly node_fields: readonly string[];
      readonly node_types: readonly [readonly string[], ...unknown[]];
    };
  };
  /** The numbers of every node. */
  readonly nodes: readonly number[];
}

/** The type of the nodes that are compiled code. */
const CODE = "code";

/** The memory the snapshot `text` holds. */
export function memoryOf(text: string): Memory {
  const { snapshot, nodes } = JSON.parse(text) as Snapshot;
  const fields = snapshot.meta.node_fields;
  const code = snapshot.meta.node_types[0].indexOf(CODE);
  const type = fields.indexOf("type");
  const size = fields.indexOf("self_size");
  if (code < 0 || type < 0 || size < 0) {
    throw new Error("a snapshot of the heap without its types and its sizes");
  }
  let whole = 0;
  let compiled = 0;
  for (let node = 0; node < nodes.length; node += fields.length) {
    const bytes = nodes[node + size] ?? 0;
    whole += bytes;
    compiled += nodes[node + type] === code ? bytes : 0;
  }
  return { whole, held: whole - compiled };
}

/** The memory of the window of `session` now. */
export async function heapOf(session: CDPSession): Promise<Memory> {
  const chunks: string[] = [];
  const keep = ({ chunk }: { chunk: string }): void => {
    chunks.push(chunk);
  };
  session.on("HeapProfiler.addHeapSnapshotChunk", keep);
  await session.send("HeapProfiler.takeHeapSnapshot", { reportProgress: false });
  session.off("HeapProfiler.addHeapSnapshotChunk", keep);
  return memoryOf(chunks.join(""));
}
