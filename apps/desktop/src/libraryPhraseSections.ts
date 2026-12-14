export const PHRASE_SECTION_LIMIT = 64;
export const MILLISECONDS_PER_SECOND = 1_000;
const MAXIMUM_MILLISECOND_ROUNDING_ERROR_MS = 0.000_001;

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

export async function applyPhraseMutationForSelectedTrack<Result>(
  trackId: string,
  getSelectedTrackId: () => string | null,
  mutation: () => Promise<Result>,
  applyResult: (result: Result) => void,
): Promise<boolean> {
  const result = await mutation();
  if (getSelectedTrackId() !== trackId) return false;
  applyResult(result);
  return true;
}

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
    Math.abs(seconds * MILLISECONDS_PER_SECOND - milliseconds) >
      MAXIMUM_MILLISECOND_ROUNDING_ERROR_MS ||
    milliseconds / MILLISECONDS_PER_SECOND > durationSeconds
  ) {
    return null;
  }
  return milliseconds;
}

export function getPhraseDraftValidationMessage(
  startValue: string,
  endValue: string,
  durationSeconds: number | null,
  savedSections: readonly PhraseSection[],
): string | null {
  if (
    durationSeconds === null ||
    !Number.isFinite(durationSeconds) ||
    durationSeconds <= 0
  ) {
    return "A known track duration is required to save a phrase section.";
  }

  const start = validatePhraseDraftTime(startValue, "Start", durationSeconds);
  if (start.message !== null) return start.message;

  const end = validatePhraseDraftTime(endValue, "End", durationSeconds);
  if (end.message !== null) return end.message;

  if (start.milliseconds >= end.milliseconds) {
    return "End time must be later than start time.";
  }

  if (savedSections.length >= PHRASE_SECTION_LIMIT) {
    return `This track already has the ${PHRASE_SECTION_LIMIT}-section limit.`;
  }

  const overlappingSection = savedSections.find(
    (section) =>
      start.milliseconds < section.endMs && end.milliseconds > section.startMs,
  );
  if (overlappingSection) {
    const sectionName = PHRASE_SECTION_LABELS[overlappingSection.kind];
    return `This range overlaps the saved ${sectionName} section (${formatPhraseTime(overlappingSection.startMs)}–${formatPhraseTime(overlappingSection.endMs)}). Choose a non-overlapping range.`;
  }

  return null;
}

type PhraseDraftTimeValidation =
  | { milliseconds: number; message: null }
  | { milliseconds: null; message: string };

function validatePhraseDraftTime(
  value: string,
  label: "Start" | "End",
  durationSeconds: number,
): PhraseDraftTimeValidation {
  if (value.trim().length === 0) {
    return { milliseconds: null, message: `${label} time is required.` };
  }

  const seconds = Number(value);
  if (!Number.isFinite(seconds)) {
    return {
      milliseconds: null,
      message: `${label} time must be a finite number.`,
    };
  }
  if (seconds < 0) {
    return { milliseconds: null, message: `${label} time cannot be negative.` };
  }
  if (seconds > durationSeconds) {
    const durationMilliseconds = Math.floor(
      durationSeconds * MILLISECONDS_PER_SECOND,
    );
    return {
      milliseconds: null,
      message: `${label} time cannot exceed the track duration (${formatPhraseTime(durationMilliseconds)}).`,
    };
  }

  const milliseconds = Math.round(seconds * MILLISECONDS_PER_SECOND);
  if (
    !Number.isSafeInteger(milliseconds) ||
    Math.abs(seconds * MILLISECONDS_PER_SECOND - milliseconds) >
      MAXIMUM_MILLISECOND_ROUNDING_ERROR_MS
  ) {
    return {
      milliseconds: null,
      message: `${label} time must use millisecond precision (for example, 1.250).`,
    };
  }

  return { milliseconds, message: null };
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
