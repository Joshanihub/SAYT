export type LibraryCatalogPage<T> = {
  items: T[];
  total: number;
  offset: number;
  limit: number;
};

export type LibraryCatalogQueryState<T> = {
  page: LibraryCatalogPage<T>;
  loading: boolean;
  error: string | null;
};

export type LibraryCatalogQueryAction<T> =
  | { type: "started"; offset: number; limit: number }
  | { type: "loaded"; page: LibraryCatalogPage<T> }
  | { type: "failed"; message: string };

export function createLibraryCatalogQueryState<T>(
  limit: number,
): LibraryCatalogQueryState<T> {
  return {
    page: { items: [], total: 0, offset: 0, limit },
    loading: true,
    error: null,
  };
}

export function reduceLibraryCatalogQuery<T>(
  state: LibraryCatalogQueryState<T>,
  action: LibraryCatalogQueryAction<T>,
): LibraryCatalogQueryState<T> {
  switch (action.type) {
    case "started":
      return {
        page: {
          items: [],
          total: 0,
          offset: action.offset,
          limit: action.limit,
        },
        loading: true,
        error: null,
      };
    case "loaded":
      return { page: action.page, loading: false, error: null };
    case "failed":
      return {
        page: {
          items: [],
          total: 0,
          offset: state.page.offset,
          limit: state.page.limit,
        },
        loading: false,
        error: action.message,
      };
  }
}
