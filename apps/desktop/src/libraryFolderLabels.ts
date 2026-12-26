export type LibraryFolderLabelSource = {
  id: number;
  path: string;
};

function pathSegments(path: string): string[] {
  return path.split(/[\\/]+/).filter(Boolean);
}

function comparisonKey(value: string): string {
  return value.normalize("NFC").toLowerCase();
}

function compactPathSegment(segment: string, hashLength: number): string {
  if (/^[a-z]:$/i.test(segment)) return segment.toUpperCase();

  const hashSuffix = segment.match(/([a-f0-9]{7,40})$/i)?.[1];
  if (hashSuffix) return hashSuffix.slice(0, hashLength).toLowerCase();

  if (segment.length <= 12) return segment;
  return `${segment.slice(0, 5)}…${segment.slice(-3)}`;
}

function compactParentLabels(
  parentSegments: readonly string[][],
  folderIds: readonly number[],
): string[] {
  const segmentCounts = new Map<string, number>();
  for (const segments of parentSegments) {
    for (const segment of segments) {
      const key = comparisonKey(segment);
      segmentCounts.set(key, (segmentCounts.get(key) ?? 0) + 1);
    }
  }

  const uniqueSegments = parentSegments.map(
    (segments) =>
      [...segments]
        .reverse()
        .find((segment) => segmentCounts.get(comparisonKey(segment)) === 1) ??
      null,
  );

  if (uniqueSegments.some((segment) => segment === null)) {
    return folderIds.map((id) => `#${id}`);
  }

  const nonNullSegments = uniqueSegments as string[];
  for (let hashLength = 7; hashLength <= 40; hashLength += 1) {
    const compact = nonNullSegments.map((segment) =>
      compactPathSegment(segment, hashLength),
    );
    if (new Set(compact.map(comparisonKey)).size === compact.length) {
      return compact;
    }
  }

  return folderIds.map((id) => `#${id}`);
}

export function createLibraryFolderDisplayLabels(
  folders: readonly LibraryFolderLabelSource[],
): ReadonlyMap<number, string> {
  const segmentsById = new Map<number, string[]>(
    folders.map((folder): [number, string[]] => [
      folder.id,
      pathSegments(folder.path),
    ]),
  );
  const labelById = new Map<number, string>();
  const groups = new Map<string, LibraryFolderLabelSource[]>();

  for (const folder of folders) {
    const segments = segmentsById.get(folder.id) ?? [];
    const folderName = (segments.at(-1) ?? folder.path) || "Local folder";
    const groupKey = comparisonKey(folderName);
    const group = groups.get(groupKey) ?? [];
    group.push(folder);
    groups.set(groupKey, group);
  }

  for (const group of groups.values()) {
    const folderNames = group.map((folder) => {
      const segments = segmentsById.get(folder.id) ?? [];
      return (segments.at(-1) ?? folder.path) || "Local folder";
    });

    if (group.length === 1) {
      labelById.set(group[0].id, folderNames[0]);
      continue;
    }

    const parentSegments = group.map((folder) =>
      (segmentsById.get(folder.id) ?? []).slice(0, -1),
    );
    const displaySuffixes = compactParentLabels(
      parentSegments,
      group.map((folder) => folder.id),
    );

    group.forEach((folder, index) => {
      labelById.set(
        folder.id,
        `${folderNames[index]} · ${displaySuffixes[index]}`,
      );
    });
  }

  return labelById;
}
