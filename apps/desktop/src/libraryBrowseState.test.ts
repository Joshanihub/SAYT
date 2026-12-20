import { describe, expect, it } from "vitest";
import { getLibraryBrowseEmptyState } from "./libraryBrowseState";

describe("library browse empty state", () => {
  it("offers folder import only for a genuinely empty library", () => {
    expect(
      getLibraryBrowseEmptyState({
        hasSearch: false,
        filterIsAll: true,
        hasActiveCollection: false,
        hasSelectedFolder: false,
        hasFolders: false,
      }),
    ).toBe("import");
  });

  it("keeps a zero-result filter from looking like an unconfigured library", () => {
    expect(
      getLibraryBrowseEmptyState({
        hasSearch: false,
        filterIsAll: false,
        hasActiveCollection: false,
        hasSelectedFolder: false,
        hasFolders: true,
      }),
    ).toBe("selection");
  });

  it("distinguishes collection, folder, and search no-result states", () => {
    expect(
      getLibraryBrowseEmptyState({
        hasSearch: false,
        filterIsAll: true,
        hasActiveCollection: true,
        hasSelectedFolder: false,
        hasFolders: true,
      }),
    ).toBe("selection");
    expect(
      getLibraryBrowseEmptyState({
        hasSearch: false,
        filterIsAll: true,
        hasActiveCollection: false,
        hasSelectedFolder: true,
        hasFolders: true,
      }),
    ).toBe("selection");
    expect(
      getLibraryBrowseEmptyState({
        hasSearch: true,
        filterIsAll: true,
        hasActiveCollection: false,
        hasSelectedFolder: false,
        hasFolders: false,
      }),
    ).toBe("search");
  });
});
