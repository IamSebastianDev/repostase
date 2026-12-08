import type { PlannedFolder } from './sweep-plan.js';

/** Adds up the folders that share a name, largest first. */
export const groupFolders = (folders: readonly PlannedFolder[]) => {
  const named = Map.groupBy(folders, (folder) => folder.path.slice(folder.path.lastIndexOf('/') + 1));
  const groups = [...named].map(([name, members]) => ({
    name,
    count: members.length,
    bytes: members.reduce((sum, folder) => sum + folder.bytes, 0),
  }));

  return groups.toSorted((a, b) => b.bytes - a.bytes);
};
