import { describe, expect, it } from "vitest";
import { applyTrackActionResultIfSelected } from "./libraryTrackAction";

describe("selected-track asynchronous actions", () => {
  it("ignores completion after selection moves to another track", async () => {
    let selectedTrackId: string | null = "track-a";
    let resolveAction!: (value: string) => void;
    const action = new Promise<string>((resolve) => {
      resolveAction = resolve;
    });
    const applied: string[] = [];
    const completion = applyTrackActionResultIfSelected(
      "track-a",
      () => selectedTrackId,
      () => action,
      (value) => applied.push(value),
    );

    selectedTrackId = "track-b";
    resolveAction("saved for track A");

    await expect(completion).resolves.toBe(false);
    expect(applied).toEqual([]);
  });

  it("ignores completion after the selection is cleared", async () => {
    let selectedTrackId: string | null = "track-a";
    let resolveAction!: (value: string) => void;
    const action = new Promise<string>((resolve) => {
      resolveAction = resolve;
    });
    const applied: string[] = [];
    const completion = applyTrackActionResultIfSelected(
      "track-a",
      () => selectedTrackId,
      () => action,
      (value) => applied.push(value),
    );

    selectedTrackId = null;
    resolveAction("saved for track A");

    await expect(completion).resolves.toBe(false);
    expect(applied).toEqual([]);
  });

  it("applies a result while its track remains selected", async () => {
    const applied: string[] = [];
    const wasApplied = await applyTrackActionResultIfSelected(
      "track-a",
      () => "track-a",
      async () => "saved for track A",
      (value) => applied.push(value),
    );

    expect(wasApplied).toBe(true);
    expect(applied).toEqual(["saved for track A"]);
  });

  it("does not apply the success result when an action fails", async () => {
    const failure = new Error("catalog write failed");
    const successMessages: string[] = [];

    await expect(
      applyTrackActionResultIfSelected(
        "track-a",
        () => "track-a",
        async () => {
          throw failure;
        },
        () => successMessages.push("Manual phrase section saved"),
      ),
    ).rejects.toBe(failure);
    expect(successMessages).toEqual([]);
  });
});
