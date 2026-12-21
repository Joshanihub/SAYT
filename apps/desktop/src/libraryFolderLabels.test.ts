import { describe, expect, it } from "vitest";
import { createLibraryFolderDisplayLabels } from "./libraryFolderLabels";

describe("library folder display labels", () => {
  it("keeps unique folder names compact", () => {
    const labels = createLibraryFolderDisplayLabels([
      { id: 1, path: "C:\\Users\\Amani\\Music\\House" },
      { id: 2, path: "D:\\Samples\\Drums" },
    ]);

    expect(labels.get(1)).toBe("House");
    expect(labels.get(2)).toBe("Drums");
  });

  it("uses the shortest parent suffix that distinguishes matching names", () => {
    const labels = createLibraryFolderDisplayLabels([
      { id: 1, path: "C:\\Music\\House\\sample-audio" },
      { id: 2, path: "D:\\Music\\House\\sample-audio" },
    ]);

    expect(labels.get(1)).toBe("sample-audio · C: › Music › House");
    expect(labels.get(2)).toBe("sample-audio · D: › Music › House");
  });

  it("uses the root location and stable id when paths are exact duplicates", () => {
    const labels = createLibraryFolderDisplayLabels([
      { id: 7, path: "C:\\Music\\sample-audio" },
      { id: 8, path: "C:\\Music\\sample-audio" },
    ]);

    expect(labels.get(7)).toBe("sample-audio · root 7");
    expect(labels.get(8)).toBe("sample-audio · root 8");
  });
});
