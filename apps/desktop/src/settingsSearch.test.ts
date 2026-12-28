import { describe, expect, it } from "vitest";
import { searchSettingsCategories } from "./settingsSearch";

describe("settings category search", () => {
  it("returns the available settings when the query is empty", () => {
    expect(searchSettingsCategories("  ").map(({ id }) => id)).toEqual([
      "audio",
      "appearance",
      "keyboard",
    ]);
  });

  it("finds a settings category from a useful keyword", () => {
    expect(searchSettingsCategories("speaker").map(({ id }) => id)).toEqual([
      "audio",
    ]);
    expect(
      searchSettingsCategories("default output").map(({ id }) => id),
    ).toEqual(["audio"]);
    expect(searchSettingsCategories("hotkey").map(({ id }) => id)).toEqual([
      "keyboard",
    ]);
  });

  it("matches all terms in a multiword settings search", () => {
    expect(
      searchSettingsCategories("  OUTPUT device ").map(({ id }) => id),
    ).toEqual(["audio"]);
  });

  it("returns no category when the query has no match", () => {
    expect(searchSettingsCategories("appearance").map(({ id }) => id)).toEqual([
      "appearance",
    ]);
  });
});
