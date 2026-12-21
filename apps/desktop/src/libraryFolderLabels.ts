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
    const maxParentDepth = Math.max(
      ...parentSegments.map((segments) => segments.length),
    );
    let uniqueSuffixes: string[] | null = null;

    for (let suffixDepth = 1; suffixDepth <= maxParentDepth; suffixDepth += 1) {
      const suffixes = parentSegments.map((segments) => {
        const suffix = segments.slice(-suffixDepth);
        return suffix.length > 0 ? suffix.join(" › ") : "root";
      });
      const uniqueSuffixCount = new Set(suffixes.map(comparisonKey)).size;

      if (uniqueSuffixCount === group.length) {
        uniqueSuffixes = suffixes;
        break;
      }
    }

    group.forEach((folder, index) => {
      const suffix = uniqueSuffixes?.[index] ?? `root ${folder.id}`;
      labelById.set(folder.id, `${folderNames[index]} · ${suffix}`);
    });
  }

  return labelById;
}
