export const PHRASE_SECTION_LIMIT = 64;
export const MILLISECONDS_PER_SECOND = 1_000;

export const PHRASE_SECTION_KINDS = [
  "intro",
  "groove",
  "build",
  "drop",
  "break",
  "climax",
  "extension",
  "outro",
] as const;

export type PhraseSectionKind = (typeof PHRASE_SECTION_KINDS)[number];

export type PhraseSection = {
  id: number;
  kind: PhraseSectionKind;
  startMs: number;
  endMs: number;
};

export const PHRASE_SECTION_LABELS: Record<PhraseSectionKind, string> = {
  intro: "Intro",
  groove: "Groove",
  build: "Build",
  drop: "Drop",
  break: "Break",
  climax: "Climax",
  extension: "Extension",
  outro: "Outro",
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isPhraseSectionKind(value: unknown): value is PhraseSectionKind {
  return (
    typeof value === "string" &&
    PHRASE_SECTION_KINDS.includes(value as PhraseSectionKind)
  );
}

export function validatePhraseSections(value: unknown): PhraseSection[] {
  if (!Array.isArray(value) || value.length > PHRASE_SECTION_LIMIT) {
    throw new Error(
      "Saved phrase sections could not be read. Refresh and retry.",
    );
  }

  const sections = value.map((item): PhraseSection => {
    if (
      !isRecord(item) ||
      !Number.isSafeInteger(item.id) ||
      (item.id as number) <= 0 ||
      !isPhraseSectionKind(item.kind) ||
      !Number.isSafeInteger(item.startMs) ||
      !Number.isSafeInteger(item.endMs) ||
      (item.startMs as number) < 0 ||
      (item.endMs as number) <= (item.startMs as number)
    ) {
      throw new Error(
        "Saved phrase sections contain invalid data. Refresh and retry.",
      );
    }
    return {
      id: item.id as number,
      kind: item.kind,
      startMs: item.startMs as number,
      endMs: item.endMs as number,
    };
  });

  sections.sort((left, right) => left.startMs - right.startMs);
  for (let index = 1; index < sections.length; index += 1) {
    if (sections[index - 1].endMs > sections[index].startMs) {
      throw new Error(
        "Saved phrase sections overlap. Correct the catalog data and retry.",
      );
    }
  }
  return sections;
}

export function phraseTimeToMilliseconds(
  value: string,
  durationSeconds: number | null,
): number | null {
  if (
    value.trim().length === 0 ||
    durationSeconds === null ||
    !Number.isFinite(durationSeconds) ||
    durationSeconds <= 0
  ) {
    return null;
  }
  const seconds = Number(value);
  const milliseconds = Math.round(seconds * MILLISECONDS_PER_SECOND);
  if (
    !Number.isFinite(seconds) ||
    seconds < 0 ||
    !Number.isSafeInteger(milliseconds) ||
    Math.abs(seconds * MILLISECONDS_PER_SECOND - milliseconds) > 0.000_001 ||
    milliseconds / MILLISECONDS_PER_SECOND > durationSeconds
  ) {
    return null;
  }
  return milliseconds;
}

export function formatPhraseTime(milliseconds: number): string {
  const wholeSeconds = Math.floor(milliseconds / MILLISECONDS_PER_SECOND);
  const minutes = Math.floor(wholeSeconds / 60);
  const seconds = String(wholeSeconds % 60).padStart(2, "0");
  const remainder = String(milliseconds % MILLISECONDS_PER_SECOND).padStart(
    3,
    "0",
  );
  return `${minutes}:${seconds}.${remainder}`;
}
