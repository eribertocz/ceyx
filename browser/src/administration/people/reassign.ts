/**
 * Reassigning a personal folder (NAV-15.4, ROL-8, CON-67.2): the act `reassign_personal_folder`
 * on the folder as read, whose `identity` it names (CON-16.9). `GET /admin/personal_folders` does
 * not give that identity, so the folder is read first, and again each time the act is asked.
 */
import type {
  Called,
  FolderDocument,
  PersonIdentity,
  ServerCalls,
} from "../../server_client/calls/index";
import type { PersonalFolder } from "./person";

/** Gives `folder` to `owner`: the folder after it, or the failure of the read or of the act. */
export async function reassign(
  calls: ServerCalls,
  folder: PersonalFolder,
  owner: PersonIdentity,
): Promise<Called<FolderDocument>> {
  const read = await calls.library().folder(folder.folder, "act");
  if (read.kind !== "document") {
    return read;
  }
  const { id, identity } = read.value;
  return calls
    .libraryActs()
    .onFolder({ id, identity }, { request: "reassign_personal_folder", owner }, "act");
}
