/** Splits a repository's path into its name and the folder below the scanned root. */
export const locate = (path: string, roots: readonly string[]) => {
  const root = roots.find((candidate) => path.startsWith(`${candidate}/`));
  const inside = root === undefined ? path : path.slice(root.length + 1);
  const cut = inside.lastIndexOf('/');

  return { folder: inside.slice(0, Math.max(cut, 0)), name: inside.slice(cut + 1) };
};
