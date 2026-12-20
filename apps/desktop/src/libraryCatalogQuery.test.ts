import { describe, expect, it } from "vitest";
import {
  createLibraryCatalogQueryState,
  reduceLibraryCatalogQuery,
} from "./libraryCatalogQuery";

describe("library catalog query state", () => {
  it("clears the previous page when a new query starts", () => {
    const state = {
      page: { items: ["old track"], total: 1, offset: 0, limit: 100 },
      loading: false,
      error: null,
    };

    expect(
      reduceLibraryCatalogQuery(state, {
        type: "started",
        offset: 100,
        limit: 100,
      }),
    ).toEqual({
      page: { items: [], total: 0, offset: 100, limit: 100 },
      loading: true,
      error: null,
    });
  });

  it("hides stale tracks after a failed query and preserves its actionable error", () => {
    const state = {
      page: { items: ["old track"], total: 1, offset: 100, limit: 100 },
      loading: true,
      error: null,
    };

    expect(
      reduceLibraryCatalogQuery(state, {
        type: "failed",
        message: "The local database is unavailable.",
      }),
    ).toEqual({
      page: { items: [], total: 0, offset: 100, limit: 100 },
      loading: false,
      error: "The local database is unavailable.",
    });
  });

  it("replaces the page after a successful query", () => {
    expect(
      reduceLibraryCatalogQuery(createLibraryCatalogQueryState<string>(100), {
        type: "loaded",
        page: { items: ["current track"], total: 1, offset: 0, limit: 100 },
      }),
    ).toEqual({
      page: { items: ["current track"], total: 1, offset: 0, limit: 100 },
      loading: false,
      error: null,
    });
  });
});
