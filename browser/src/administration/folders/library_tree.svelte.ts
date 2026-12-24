/**
 * The folders of the library, kept for the visit (NAV-18.1): what the screen shows is asked for
 * first, one level at a time with `parent`; every page of `GET /folders` is read behind it, one after
 * the other, only while a screen that has the tree is open, and none twice. What an act of the person
 * touched is read again at once, and what an event named, when the person next opens a folder.
 */
import type { Identifier } from "../../contracts";
import type {
  Called,
  FolderDocument,
  Page,
  PersonIdentity,
  ServerCalls,
} from "../../server_client/calls/index";
import { type ShownFailure, isNotFound, shownFailure } from "./failure";
import {
  FOLDERS_A_PAGE,
  type FolderTree,
  NOTHING_READ,
  type TreeFailure,
  isOthersPersonal,
  knowsFoldersOf,
  wholeTree,
  withFoldersOf,
  withPage,
  withWay,
} from "./tree";

/** A read of the pages of every folder, as far as it went. */
interface Reading {
  /** The folders read, in the order of the pages. */
  readonly folders: readonly FolderDocument[];
  /** The cursor of the next page; none before the first one. */
  readonly after?: string;
}

/** The read of a page that did not answer a page. */
class ReadFailed extends Error {
  /** What it answered. */
  readonly failure: TreeFailure;

  constructor(failure: TreeFailure) {
    super(failure.kind);
    this.failure = failure;
  }
}

/** The value `called` answered; it throws what else it did. */
function answered<T>(called: Called<T>): T {
  if (called.kind !== "document") {
    throw new ReadFailed(called);
  }
  return called.value;
}

/** The folders of the library, kept for the visit. */
export class LibraryTree {
  /** The folders known now. */
  tree: FolderTree = $state.raw(NOTHING_READ);
  /** What the Error state shows, once a read failed; nothing more is read until "Retry". */
  failure: ShownFailure | undefined = $state.raw();

  /** Whether the way to a folder opened was read once: its levels are open from the first drawing. */
  #hasWay = $state(false);
  readonly #calls: ServerCalls;
  readonly #self: PersonIdentity;
  /** The levels being read, by the folder that holds them. */
  readonly #asked = new Map<string, Promise<void>>();
  /** What a failed read asks again (NAV-18.5). */
  #failed: (() => Promise<void>)[] = [];
  /** The folders an event named, or all of them, to read again when the person next opens one. */
  #marked: Map<string, Identifier> | "all" = new Map();
  #pages: Reading = { folders: [] };
  /** The tree the pages are read into again, while the one shown stays; none the first time. */
  #next: FolderTree | undefined;
  #isFollowed = false;
  /** The pages being read, until the last one or until the person leaves. */
  #reading: Promise<void> | undefined;

  /** The folders the person `self` may view, read through `calls`. */
  constructor(calls: ServerCalls, self: PersonIdentity) {
    this.#calls = calls;
    this.#self = self;
  }

  /**
   * What a tree on the screen draws; none until nothing can come over what it draws, which would move
   * it (UXQ-1.2): the person's own folder, the first of all, and the way to the open folder are known,
   * and a folder at the top is drawn in its turn, when the pages reach it. It is worked out each time,
   * as a value derived here would end with the screen that first asked for the tree.
   */
  get drawn(): FolderTree | undefined {
    const { tree } = this;
    if (tree.isWhole) {
      return tree;
    }
    const isOwn = (folder: FolderDocument): boolean => folder.kind === "personal";
    return this.#hasWay && tree.roots.some(isOwn)
      ? { ...tree, roots: tree.roots.filter((top) => isOwn(top) || !tree.way.has(top.id.text)) }
      : undefined;
  }

  /**
   * The person opens `folder`, or the top without one: what the screen shows of it is read first.
   * With a tree on the screen, or at the top, the pages of every folder follow.
   */
  async open(folder: FolderDocument | undefined, hasTree: boolean): Promise<void> {
    const marked = this.#marked;
    this.#marked = new Map();
    if (marked === "all") {
      void this.#readAgain();
    }
    const reads: Promise<void>[] = [];
    if (folder !== undefined) {
      this.#noticeTop(folder);
      const isMarked = marked === "all" || marked.delete(folder.id.text);
      reads.push(isMarked ? this.#askAgain(folder.id) : this.foldersOf(folder.id));
      reads.push(this.#read(() => this.#readWayTo(folder, hasTree)));
    } else {
      this.#hasWay = true;
    }
    if (hasTree || folder === undefined) {
      this.follow();
    } else {
      this.leave();
    }
    await Promise.all(reads);
    if (marked !== "all") {
      await this.#read(() => this.#readMarked([...marked.values()]));
    }
  }

  /** `folder` was just read: at the top and another than the one known, the top changed. */
  #noticeTop(folder: FolderDocument): void {
    const known = this.tree.byId.get(folder.id.text) ?? folder;
    const isTop = folder.parent === undefined || known.parent === undefined;
    if (isTop && known.identity !== folder.identity) {
      void this.#readAgain();
    }
  }

  /** A part of the screen needs every folder: their pages are read, from where they were left. */
  follow(): void {
    this.#isFollowed = true;
    void this.#readPages();
  }

  /** The person left the screen: no page is asked for until they come back. */
  leave(): void {
    this.#isFollowed = false;
  }

  /** Reads the folders directly in `parent`, once, unless they are known. */
  async foldersOf(parent: Identifier): Promise<void> {
    if (!knowsFoldersOf(this.tree, parent.text)) {
      await this.#askFor(parent);
    }
  }

  /** Keeps `folders`, just read, as every folder directly in `parent`. */
  keepLevel(parent: Identifier, folders: readonly FolderDocument[]): void {
    this.tree = withFoldersOf(this.tree, parent, folders);
    this.#next &&= withFoldersOf(this.#next, parent, folders);
  }

  /** Asks again for what failed, and goes on. */
  async retry(): Promise<void> {
    this.failure = undefined;
    await Promise.all([this.#readPages(), ...this.#failed.splice(0).map((read) => read())]);
  }

  /**
   * An act of the person changed what `parents` hold, the top where one is `undefined`: they are read
   * again, and the top, which has no `parent` to ask with, by reading the pages again.
   */
  async touched(parents: readonly (Identifier | undefined)[]): Promise<void> {
    const levels = parents.map((parent) =>
      parent === undefined ? this.#readAgain() : this.#askAgain(parent),
    );
    await Promise.all(levels);
  }

  /**
   * An event named the folder `folder`, or every folder without one. Nothing changes until the person
   * next opens a folder.
   */
  mark(folder: Identifier | undefined): void {
    if (folder === undefined) {
      this.#marked = "all";
    } else if (this.#marked !== "all") {
      this.#marked.set(folder.text, folder);
    }
  }

  /** Reads every page again behind the tree shown, which stays until the last one. */
  #readAgain(): Promise<void> {
    this.#pages = { folders: [] };
    this.#next = NOTHING_READ;
    return this.#readPages();
  }

  /** Does `read`; the Error state shows the failure of one, and "Retry" does `again`. */
  async #read(read: () => Promise<void>, again = () => this.#read(read)): Promise<void> {
    try {
      await read();
    } catch (error) {
      if (!(error instanceof ReadFailed)) {
        throw error;
      }
      this.failure = shownFailure(error.failure);
      this.#failed.push(again);
    }
  }

  /**
   * Reads the pages that are left, one at a time, while a screen follows them. It looks again once it
   * ended: a screen may have asked for them in that moment.
   */
  #readPages(): Promise<void> {
    const again = () => this.#readPages();
    this.#reading ??= this.#read(() => this.#readFollowed(), again)
      .finally(() => {
        this.#reading = undefined;
      })
      .then(() => (this.#isLeft() ? this.#readPages() : undefined));
    return this.#reading;
  }

  /** Reads page after page, each after what the screen asked for by itself. */
  async #readFollowed(): Promise<void> {
    while (this.#isLeft()) {
      await Promise.all(this.#asked.values());
      await this.#readPage();
    }
  }

  /** Whether a page is left to read, and a screen follows them. */
  #isLeft(): boolean {
    const isDone = this.tree.isWhole && this.#next === undefined;
    return this.#isFollowed && !isDone && this.failure === undefined;
  }

  /** Reads the next page into the tree, or into the one that takes its place after the last one. */
  async #readPage(): Promise<void> {
    const pages = this.#pages;
    const cursor = pages.after === undefined ? {} : { after: pages.after };
    const page = answered(
      await this.#calls.library().folders({ limit: FOLDERS_A_PAGE, ...cursor }, "act"),
    );
    if (pages !== this.#pages) {
      return;
    }
    const folders = [...pages.folders, ...page.items];
    const tree = withPage(this.#next ?? this.tree, page.items, this.#self);
    if (page.after !== undefined) {
      this.#pages = { folders, after: page.after };
      this.#keep(tree);
      return;
    }
    this.#pages = { folders: [] };
    this.#next = undefined;
    this.tree = wholeTree(tree, folders);
  }

  /** Keeps `tree`, what the pages gave so far: shown, or beside the one shown. */
  #keep(tree: FolderTree): void {
    if (this.#next === undefined) {
      this.tree = tree;
    } else {
      this.#next = tree;
    }
  }

  /** Reads the folders directly in `parent`; asked for again meanwhile, it is one read. */
  #askFor(parent: Identifier): Promise<void> {
    const asked = this.#asked.get(parent.text);
    if (asked !== undefined) {
      return asked;
    }
    const reading = this.#read(() => this.#readLevel(parent)).finally(() => {
      this.#asked.delete(parent.text);
    });
    this.#asked.set(parent.text, reading);
    return reading;
  }

  /** Reads the folders directly in `parent` as they are now: after a read that began before. */
  async #askAgain(parent: Identifier): Promise<void> {
    await this.#asked.get(parent.text);
    await this.#askFor(parent);
  }

  /** Reads every page of the folders directly in `parent`. */
  async #readLevel(parent: Identifier): Promise<void> {
    const folders: FolderDocument[] = [];
    let after: string | undefined;
    do {
      const cursor = after === undefined ? {} : { after };
      const page: Page<FolderDocument> = answered(
        await this.#calls.library().folders({ parent, limit: FOLDERS_A_PAGE, ...cursor }, "act"),
      );
      folders.push(...page.items);
      after = page.after;
    } while (after !== undefined);
    this.keepLevel(parent, folders);
  }

  /**
   * Reads the folders above `folder`, up to the first one the person may not view, for the Breadcrumb
   * and, with a tree, the levels it opens to show it.
   */
  async #readWayTo(folder: FolderDocument, hasTree: boolean): Promise<void> {
    if (isOthersPersonal(folder, this.#self)) {
      return;
    }
    const levels: Promise<void>[] = [];
    let below = folder;
    this.tree = withWay(this.tree, folder, folder.parent === undefined);
    while (below.parent !== undefined) {
      const above = await this.#folderAbove(below.parent);
      if (above === undefined) {
        this.tree = withWay(this.tree, below, true);
        break;
      }
      this.tree = withWay(this.tree, above, above.parent === undefined);
      if (hasTree) {
        levels.push(this.foldersOf(above.id));
      }
      below = above;
    }
    await Promise.all(levels);
    this.#hasWay = true;
  }

  /** The folder `id`, read when it is not known; none when the person may not view it. */
  async #folderAbove(id: Identifier): Promise<FolderDocument | undefined> {
    const known = this.tree.byId.get(id.text);
    if (known !== undefined || this.tree.isWhole) {
      return known;
    }
    const called = await this.#calls.library().folder(id, "act");
    if (isNotFound(called)) {
      return undefined;
    }
    const folder = answered(called);
    return isOthersPersonal(folder, this.#self) ? undefined : folder;
  }

  /** Reads again each of `marked`, one after the other: its folders, and the top when it is there. */
  async #readMarked(marked: readonly Identifier[]): Promise<void> {
    for (const id of marked) {
      const known = this.tree.byId.get(id.text);
      const called = await this.#calls.library().folder(id, "act");
      const now = isNotFound(called) ? undefined : answered(called);
      const wasTop = known !== undefined && known.parent === undefined;
      const isTop = now !== undefined && now.parent === undefined;
      if ((wasTop || isTop) && known?.identity !== now?.identity) {
        void this.#readAgain();
      }
      if (now !== undefined && knowsFoldersOf(this.tree, id.text)) {
        await this.#askAgain(id);
      }
    }
  }
}
