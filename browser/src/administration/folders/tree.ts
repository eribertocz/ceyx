/**
 * The tree of folders (NAV-18.1): built from every page of `GET /folders`, read one after the
 * other when the screen opens, so that a level opens without a read. First the person's own
 * personal folder, then the shared folders at the top, each level in the order of the answer, the
 * order `name` of CON-16.4. A personal folder of another person is not in it (ROL-9.6), but in the
 * area Folders of Administration, whose tree holds every folder (NAV-15.3): there they come last.
 */
import type { TreeNode } from "../../base_components";
import type { Identifier } from "../../contracts";
import type { IconName } from "../../icons";
import type {
  Called,
  FolderDocument,
  PersonIdentity,
  ServerCalls,
} from "../../server_client/calls/index";
import { folderItem, iconOf } from "./items";

/** The name of an item of the Tree, and its icon. */
export interface FolderName {
  /** The name of the folder, as its author wrote it. */
  readonly text: { readonly content: string };
  /** The icon of its kind. */
  readonly icon: IconName;
}

/** The folders the person may view, by `id`, with their children in their order. */
export interface FolderTree {
  /** Every folder of the tree, by the text of its `id`. */
  readonly byId: ReadonlyMap<string, FolderDocument>;
  /** The folders at the top: the person's own personal folder first. */
  readonly roots: readonly FolderDocument[];
  /** The folders directly in each folder, by the text of its `id`, in their order. */
  readonly children: ReadonlyMap<string, readonly FolderDocument[]>;
}

/** Whether `folder` is a personal folder of someone other than `self` (ROL-9.6). */
function isOthersPersonal(folder: FolderDocument, self: PersonIdentity): boolean {
  return (
    folder.kind === "personal" &&
    (folder.owner?.issuer !== self.issuer || folder.owner.subject !== self.subject)
  );
}

/**
 * The tree of `folders`, read in the order of the answer, for the person `self`. In Administration
 * it also holds the personal folders of everyone else, last, in the order of `everyone`, their
 * `id`s in the order of `GET /admin/personal_folders` (NAV-15.3).
 */
export function folderTreeOf(
  folders: readonly FolderDocument[],
  self: PersonIdentity,
  everyone?: readonly string[],
): FolderTree {
  const kept =
    everyone === undefined ? folders.filter((folder) => !isOthersPersonal(folder, self)) : folders;
  const byId = new Map(kept.map((folder) => [folder.id.text, folder]));
  const children = new Map<string, FolderDocument[]>();
  const tops: FolderDocument[] = [];
  for (const folder of kept) {
    const parent = folder.parent?.text;
    if (parent === undefined || !byId.has(parent)) {
      tops.push(folder);
    } else {
      children.set(parent, [...(children.get(parent) ?? []), folder]);
    }
  }
  const others = tops.filter((folder) => isOthersPersonal(folder, self));
  const place = new Map(everyone?.map((id, index) => [id, index]));
  others.sort((one, other) => placeIn(place, one) - placeIn(place, other));
  const roots = [
    ...tops.filter((folder) => folder.kind === "personal" && !others.includes(folder)),
    ...tops.filter((folder) => folder.kind !== "personal"),
    ...others,
  ];
  return { byId, roots, children };
}

/** The place of `folder` in `places`; after every other when it has none. */
function placeIn(places: ReadonlyMap<string, number>, folder: FolderDocument): number {
  return places.get(folder.id.text) ?? places.size;
}

/** The name of the folder `id` in `tree`, or its `id` when the tree does not hold it. */
export function folderNameIn(tree: FolderTree, id: string): string {
  return tree.byId.get(id)?.name ?? id;
}

/** Calls `then` with the folder `id` of `tree`, the one a Tree chose; nothing for another `id`. */
export function whenChosen(
  tree: FolderTree,
  id: string,
  then: (folder: FolderDocument) => void,
): void {
  const folder = tree.byId.get(id);
  if (folder !== undefined) {
    then(folder);
  }
}

/** The folders directly in `folder`, or at the top without one. */
export function childrenOf(
  tree: FolderTree,
  folder: Identifier | undefined,
): readonly FolderDocument[] {
  return folder === undefined ? tree.roots : (tree.children.get(folder.text) ?? []);
}

/** The folders from the top down to `folder`, itself last; none when it is not in the tree. */
export function pathTo(tree: FolderTree, folder: Identifier): readonly FolderDocument[] {
  const path: FolderDocument[] = [];
  let current = tree.byId.get(folder.text);
  while (current !== undefined && !path.includes(current)) {
    path.unshift(current);
    current = current.parent === undefined ? undefined : tree.byId.get(current.parent.text);
  }
  return path;
}

/** The `id`s of the ancestors of `folder`, from the top: the items a Tree opens to show it. */
export function ancestorsOf(tree: FolderTree, folder: Identifier | undefined): readonly string[] {
  return folder === undefined
    ? []
    : pathTo(tree, folder)
        .slice(0, -1)
        .map((each) => each.id.text);
}

/** `folder` and every folder under it, by the text of their `id` (NAV-19.5). */
export function folderAndUnder(tree: FolderTree, folder: Identifier): ReadonlySet<string> {
  const found = new Set<string>([folder.text]);
  const waiting = [folder.text];
  for (let next = waiting.pop(); next !== undefined; next = waiting.pop()) {
    for (const child of tree.children.get(next) ?? []) {
      found.add(child.id.text);
      waiting.push(child.id.text);
    }
  }
  return found;
}

/** The nodes of the Tree of `tree`, without the folders of `left`. */
export function treeNodesOf(
  tree: FolderTree,
  left: ReadonlySet<string> = new Set(),
): readonly TreeNode<FolderName>[] {
  const nodeOf = (folder: FolderDocument): TreeNode<FolderName> => {
    const children = (tree.children.get(folder.id.text) ?? []).filter(
      (child) => !left.has(child.id.text),
    );
    return {
      id: folder.id.text,
      name: { text: { content: folder.name }, icon: iconOf(folderItem(folder)) },
      hasChildren: children.length > 0,
      children: children.map(nodeOf),
    };
  };
  return tree.roots.filter((folder) => !left.has(folder.id.text)).map(nodeOf);
}

/** A read of every page that failed: the failure of the page that failed. */
export type TreeFailure = Exclude<Called<unknown>, { readonly kind: "document" }>;

/** The outcome of reading the tree: every folder the person may view, or the read that failed. */
export type TreeReading =
  | { readonly kind: "read"; readonly folders: readonly FolderDocument[] }
  | { readonly kind: "failed"; readonly failure: TreeFailure };

/** Reads every page of `GET /folders`, one after the other (NAV-18.1). */
export async function readEveryFolder(calls: ServerCalls): Promise<TreeReading> {
  const folders: FolderDocument[] = [];
  let after: string | undefined;
  do {
    const called = await calls.library().folders(after === undefined ? {} : { after }, "act");
    if (called.kind !== "document") {
      return { kind: "failed", failure: called };
    }
    folders.push(...called.value.items);
    after = called.value.after;
  } while (after !== undefined);
  return { kind: "read", folders };
}

/** A folder in the order of the tree, with its depth, from 1 at the top. */
export interface PlacedFolder {
  /** The folder. */
  readonly folder: FolderDocument;
  /** Its depth. */
  readonly level: number;
}

/** Every folder of `tree` in its order, each before those under it (NAV-21.10). */
export function foldersInOrder(tree: FolderTree): readonly PlacedFolder[] {
  const placed: PlacedFolder[] = [];
  const left: PlacedFolder[] = tree.roots.map((folder) => ({ folder, level: 1 })).reverse();
  for (let next = left.pop(); next !== undefined; next = left.pop()) {
    placed.push(next);
    const under = tree.children.get(next.folder.id.text) ?? [];
    for (const folder of [...under].reverse()) {
      left.push({ folder, level: next.level + 1 });
    }
  }
  return placed;
}
