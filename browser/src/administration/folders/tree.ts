/**
 * The tree of folders (NAV-18.1): the folders read so far, from the pages of `GET /folders` and from
 * the reads of one level; a tree is never changed, and a read gives another one. First the person's own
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

/** The folders a page asks for: the most of one (CON-64.3), so that few pages are read. */
export const FOLDERS_A_PAGE = 200;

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
  /** The folders whose own folders were read by themselves, every one of them. */
  readonly known: ReadonlySet<string>;
  /** The folders at the top known only as the way to the open folder, not from a page. */
  readonly way: ReadonlySet<string>;
  /** Whether every folder is in the tree. */
  readonly isWhole: boolean;
}

/** The tree before anything was read. */
export const NOTHING_READ: FolderTree = {
  byId: new Map(),
  roots: [],
  children: new Map(),
  known: new Set(),
  way: new Set(),
  isWhole: false,
};

/** Whether `folder` is a personal folder of someone other than `self` (ROL-9.6). */
export function isOthersPersonal(folder: FolderDocument, self: PersonIdentity): boolean {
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
  const tops = kept.filter(
    (folder) => folder.parent === undefined || !byId.has(folder.parent.text),
  );
  const others = tops.filter((folder) => isOthersPersonal(folder, self));
  const place = new Map(everyone?.map((id, index) => [id, index]));
  others.sort((one, other) => placeIn(place, one) - placeIn(place, other));
  const own = tops.filter((folder) => !isOthersPersonal(folder, self));
  return {
    byId,
    roots: [...personalFirst(own), ...others],
    children: withChildren(new Map(), kept),
    known: new Set(),
    way: new Set(),
    isWhole: true,
  };
}

/** `folders` with the personal one, the person's own, first (NAV-18.1). */
function personalFirst(folders: readonly FolderDocument[]): readonly FolderDocument[] {
  return [
    ...folders.filter((folder) => folder.kind === "personal"),
    ...folders.filter((folder) => folder.kind !== "personal"),
  ];
}

/** `children` with each of `folders` after those already in the folder that holds it. */
function withChildren(
  children: FolderTree["children"],
  folders: readonly FolderDocument[],
): FolderTree["children"] {
  const added = new Map<string, FolderDocument[]>();
  for (const folder of folders) {
    if (folder.parent !== undefined) {
      const beside = added.get(folder.parent.text) ?? [...(children.get(folder.parent.text) ?? [])];
      beside.push(folder);
      added.set(folder.parent.text, beside);
    }
  }
  return new Map([...children, ...added]);
}

/**
 * `tree` with the folders of the next page of `GET /folders`, for the person `self`. The pages come
 * in the order `name`, so a folder at the top goes after those of the pages before it and before
 * one that was only read as the way to the open folder (`withWay`).
 */
export function withPage(
  tree: FolderTree,
  page: readonly FolderDocument[],
  self: PersonIdentity,
): FolderTree {
  const kept = page.filter((folder) => !isOthersPersonal(folder, self));
  const tops = kept.filter((folder) => folder.parent === undefined);
  const isNew = (folder: FolderDocument): boolean => !tree.known.has(folder.parent?.text ?? "");
  return {
    ...tree,
    byId: withFolders(tree.byId, kept),
    roots: tops.length === 0 ? tree.roots : rootsWith(tree, tops),
    children: withChildren(tree.children, kept.filter(isNew)),
    way: withoutThose(tree.way, tops),
  };
}

/** `byId` with each of `folders`, in the place of what was read of it before. */
function withFolders(
  byId: FolderTree["byId"],
  folders: readonly FolderDocument[],
): FolderTree["byId"] {
  return new Map([...byId, ...folders.map((folder) => [folder.id.text, folder] as const)]);
}

/** `ids` without those of `folders`. */
function withoutThose(
  ids: ReadonlySet<string>,
  folders: readonly FolderDocument[],
): ReadonlySet<string> {
  const gone = new Set(folders.map((folder) => folder.id.text));
  return new Set([...ids].filter((id) => !gone.has(id)));
}

/** The folders at the top of `tree` with `tops`, those of the next page. */
function rootsWith(tree: FolderTree, tops: readonly FolderDocument[]): readonly FolderDocument[] {
  const way = withoutThose(tree.way, tops);
  const isPaged = (folder: FolderDocument): boolean => !tree.way.has(folder.id.text);
  const isAhead = (folder: FolderDocument): boolean => way.has(folder.id.text);
  return personalFirst([...tree.roots.filter(isPaged), ...tops, ...tree.roots.filter(isAhead)]);
}

/**
 * `tree` with `folder`, a folder on the way to the open one. One that `isTop`, since nothing the
 * person may view holds it, is at the top.
 */
export function withWay(tree: FolderTree, folder: FolderDocument, isTop: boolean): FolderTree {
  const id = folder.id.text;
  const byId = withFolders(tree.byId, [folder]);
  return !isTop || tree.roots.some((root) => root.id.text === id)
    ? { ...tree, byId }
    : {
        ...tree,
        byId,
        roots: personalFirst([...tree.roots, folder]),
        way: new Set([...tree.way, id]),
      };
}

/** `tree` with `folders`, every folder directly in `parent`, in the place of those it held. */
export function withFoldersOf(
  tree: FolderTree,
  parent: Identifier,
  folders: readonly FolderDocument[],
): FolderTree {
  const here = new Set(folders.map((folder) => folder.id.text));
  const gone = (tree.children.get(parent.text) ?? []).filter(
    ({ id }) => !here.has(id.text) && tree.byId.get(id.text)?.parent?.text === parent.text,
  );
  const byId = new Map(withFolders(tree.byId, folders));
  for (const { id } of gone) {
    byId.delete(id.text);
  }
  return {
    ...tree,
    byId,
    children: new Map([...tree.children, [parent.text, folders]]),
    known: new Set([...tree.known, parent.text]),
  };
}

/**
 * `tree` once its last page is in it. `inOrder` are the folders of every page: one whose parent the
 * person may not view stands at the top, in its place among them.
 */
export function wholeTree(tree: FolderTree, inOrder: readonly FolderDocument[]): FolderTree {
  const tops = inOrder
    .flatMap(({ id }) => tree.byId.get(id.text) ?? [])
    .filter(({ parent }) => parent === undefined || !tree.byId.has(parent.text));
  return { ...tree, roots: personalFirst(tops), way: new Set(), isWhole: true };
}

/** The folders directly in `folder`; none while they are not known. */
export function foldersKnownIn(
  tree: FolderTree,
  folder: Identifier,
): readonly FolderDocument[] | undefined {
  return knowsFoldersOf(tree, folder.text) ? childrenOf(tree, folder) : undefined;
}

/** Whether every folder directly in the folder `id` is in `tree`. */
export function knowsFoldersOf(tree: FolderTree, id: string): boolean {
  return tree.isWhole || tree.known.has(id);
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

/**
 * The nodes of the Tree of `tree`, without the folders of `left`. The nodes under one are made when
 * the Tree opens it, so that a tree of 10 000 folders costs what is on the screen. One whose folders
 * are not known yet keeps the mark of a level that opens, and has no children to show (NAV-18.1).
 */
export function treeNodesOf(
  tree: FolderTree,
  left: ReadonlySet<string> = new Set(),
): readonly TreeNode<FolderName>[] {
  const isKept = (folder: FolderDocument): boolean => !left.has(folder.id.text);
  const nodeOf = (folder: FolderDocument): TreeNode<FolderName> => {
    const id = folder.id.text;
    const name = { text: { content: folder.name }, icon: iconOf(folderItem(folder)) };
    if (!knowsFoldersOf(tree, id)) {
      return { id, name, hasChildren: true };
    }
    const under = (tree.children.get(id) ?? []).filter(isKept);
    return {
      id,
      name,
      hasChildren: under.length > 0,
      get children() {
        return under.map(nodeOf);
      },
    };
  };
  return tree.roots.filter(isKept).map(nodeOf);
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
    const called = await calls
      .library()
      .folders({ limit: FOLDERS_A_PAGE, ...(after === undefined ? {} : { after }) }, "act");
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
