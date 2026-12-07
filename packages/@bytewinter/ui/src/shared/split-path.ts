/** Splits a path into its folder and its last segment. */
export const splitPath = (path: string) => {
  const cut = path.lastIndexOf('/');

  return { folder: path.slice(0, cut), name: path.slice(cut + 1) };
};
