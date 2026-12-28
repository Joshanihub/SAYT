import { describe, expect, it } from "vitest";
import { getLibraryRowWindow, LIBRARY_ROW_HEIGHT } from "./libraryRowWindow";

describe("library row window", () => {
  it("handles an empty collection", () => {
    expect(getLibraryRowWindow(0, 0, 500)).toEqual({
      start: 0,
      end: 0,
      before: 0,
      after: 0,
    });
  });

  it("renders a bounded window while preserving total scroll height", () => {
    const window = getLibraryRowWindow(10_000, 500 * LIBRARY_ROW_HEIGHT, 520);
    expect(window.start).toBe(496);
    expect(window.end - window.start).toBe(18);
    expect(
      window.before +
        (window.end - window.start) * LIBRARY_ROW_HEIGHT +
        window.after,
    ).toBe(10_000 * LIBRARY_ROW_HEIGHT);
  });

  it("clamps the end to the available rows", () => {
    expect(getLibraryRowWindow(3, 0, 900).end).toBe(3);
    expect(getLibraryRowWindow(3, 10_000, 900).end).toBe(3);
  });
});
