export type LibraryBrowseEmptyState = "search" | "import" | "selection";

export function getLibraryBrowseEmptyState({
  hasSearch,
  filterIsAll,
  hasActiveCollection,
  hasSelectedFolder,
  hasFolders,
}: {
  hasSearch: boolean;
  filterIsAll: boolean;
  hasActiveCollection: boolean;
  hasSelectedFolder: boolean;
  hasFolders: boolean;
}): LibraryBrowseEmptyState {
  if (hasSearch) return "search";
  if (
    !hasFolders &&
    filterIsAll &&
    !hasActiveCollection &&
    !hasSelectedFolder
  ) {
    return "import";
  }
  return "selection";
}
