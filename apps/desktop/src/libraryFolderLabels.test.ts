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

  it("uses a compact unique path segment for matching folder names", () => {
    const labels = createLibraryFolderDisplayLabels([
      { id: 1, path: "C:\\Music\\House\\sample-audio" },
      { id: 2, path: "D:\\Music\\House\\sample-audio" },
    ]);

    expect(labels.get(1)).toBe("sample-audio · C:");
    expect(labels.get(2)).toBe("sample-audio · D:");
  });

  it("keeps package-folder labels distinct within the narrow navigation rail", () => {
    const labels = createLibraryFolderDisplayLabels([
      {
        id: 1,
        path: "C:\\Dev\\SAYT\\release\\SAYT-Windows-Alpha-0.1.0-8ae3f7ae753f\\sample-audio",
      },
      {
        id: 2,
        path: "C:\\Dev\\SAYT\\release\\SAYT-Windows-Alpha-0.1.0-b427158f1584\\sample-audio",
      },
    ]);

    expect(labels.get(1)).toBe("sample-audio · 8ae3f7a");
    expect(labels.get(2)).toBe("sample-audio · b427158");
  });

  it("uses a compact stable id when paths are exact duplicates", () => {
    const labels = createLibraryFolderDisplayLabels([
      { id: 7, path: "C:\\Music\\sample-audio" },
      { id: 8, path: "C:\\Music\\sample-audio" },
    ]);

    expect(labels.get(7)).toBe("sample-audio · #7");
    expect(labels.get(8)).toBe("sample-audio · #8");
  });
});
