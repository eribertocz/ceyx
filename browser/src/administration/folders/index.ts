/**
 * The view of folders: the tree, the list of the open folder, the menu of an item, the Trash bin
 * and the dialogs of folders and entries (NAV-18 to NAV-20), and the area Folders of
 * Administration (NAV-15.3).
 */
export { default as FolderView } from "./FolderView.svelte";
export { default as FoldersArea } from "./FoldersArea.svelte";
export { default as ItemMenu } from "./ItemMenu.svelte";
export { default as TrashView } from "./TrashView.svelte";
export type { FolderPorts, Places, PersonLists, ScreenNotice, ScreenVoice } from "./ports";
export { VisitView } from "./visit.svelte";
