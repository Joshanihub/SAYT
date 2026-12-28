export const LIBRARY_ROW_HEIGHT = 52;
const OVERSCAN_ROWS = 4;

export function getLibraryRowWindow(
  count: number,
  scrollTop: number,
  viewportHeight: number,
) {
  const start = Math.min(
    count,
    Math.max(0, Math.floor(scrollTop / LIBRARY_ROW_HEIGHT) - OVERSCAN_ROWS),
  );
  const end = Math.min(
    count,
    start +
      Math.ceil(Math.max(0, viewportHeight) / LIBRARY_ROW_HEIGHT) +
      OVERSCAN_ROWS * 2,
  );
  return {
    start,
    end,
    before: start * LIBRARY_ROW_HEIGHT,
    after: (count - end) * LIBRARY_ROW_HEIGHT,
  };
}
