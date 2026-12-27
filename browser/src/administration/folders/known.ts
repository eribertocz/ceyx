/**
 * The folders a screen of folders draws from: those of the library kept for the visit, or every folder
 * of the installation in Administration.
 */
import type { Identifier } from "../../contracts";
import type { FolderDocument } from "../../server_client/calls/index";
import type { ShownFailure } from "./failure";
import type { FolderTree } from "./tree";

/** The folders known now, and the failure of a read of them, if any. */
export interface KnownFolders {
  /** The folders known now. */
  readonly tree: FolderTree;
  /** What a tree or a list of those at the top draws; none until nothing can come over it. */
  readonly drawn: FolderTree | undefined;
  /** What the Error state shows, once a read failed. */
  readonly failure: ShownFailure | undefined;
  /** Keeps `folders`, just read, as every folder directly in `parent`. */
  readonly keepLevel: (parent: Identifier, folders: readonly FolderDocument[]) => void;
}
