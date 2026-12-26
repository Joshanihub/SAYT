import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";

const STORAGE_KEY = "sayt.studio.arrangement.v1";
const MAX_DURATION_MS = 600_000;
const MAX_CLIPS = 64;
const LANE_COUNT = 4;

type StudioClip = {
  id: string;
  trackId: string;
  title: string;
  sourceDurationMs: number;
  startMs: number;
  sourceOffsetMs: number;
  durationMs: number;
  gain: number;
  lane: number;
};
type Arrangement = { name: string; clips: StudioClip[]; muted: boolean[] };
type ExportReport = {
  durationMs: number;
  sampleRate: number;
  peakBeforeNormalization: number;
  appliedGain: number;
};

function emptyArrangement(): Arrangement {
  return {
    name: "Untitled arrangement",
    clips: [],
    muted: Array<boolean>(LANE_COUNT).fill(false),
  };
}

function readArrangement(): Arrangement {
  try {
    const saved = JSON.parse(
      window.localStorage.getItem(STORAGE_KEY) ?? "null",
    ) as Arrangement | null;
    if (
      !saved ||
      typeof saved.name !== "string" ||
      !Array.isArray(saved.clips) ||
      !Array.isArray(saved.muted)
    )
      return emptyArrangement();
    const clips = saved.clips
      .filter(
        (clip) =>
          clip &&
          typeof clip.id === "string" &&
          typeof clip.trackId === "string" &&
          typeof clip.title === "string" &&
          Number.isSafeInteger(clip.sourceDurationMs) &&
          Number.isSafeInteger(clip.startMs) &&
          Number.isSafeInteger(clip.sourceOffsetMs) &&
          Number.isSafeInteger(clip.durationMs) &&
          clip.startMs >= 0 &&
          clip.sourceOffsetMs >= 0 &&
          clip.durationMs > 0 &&
          clip.startMs + clip.durationMs <= MAX_DURATION_MS &&
          clip.sourceOffsetMs + clip.durationMs <= clip.sourceDurationMs &&
          Number.isFinite(clip.gain) &&
          clip.gain >= 0 &&
          clip.gain <= 2 &&
          Number.isInteger(clip.lane) &&
          clip.lane >= 0 &&
          clip.lane < LANE_COUNT,
      )
      .slice(0, MAX_CLIPS);
    return {
      name: saved.name.slice(0, 80),
      clips,
      muted: Array.from(
        { length: LANE_COUNT },
        (_, lane) => saved.muted[lane] === true,
      ),
    };
  } catch {
    return emptyArrangement();
  }
}

export function useStudioArrangement() {
  const [project, setProject] = useState<Arrangement>(readArrangement);
  const [message, setMessage] = useState("");

  function save(next: Arrangement) {
    setProject(next);
    try {
      window.localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
    } catch {
      setMessage("Studio changes could not be saved on this device.");
    }
  }

  function addTrack(
    trackId: string,
    title: string,
    seconds: number | null,
  ): boolean {
    if (seconds === null || !Number.isFinite(seconds) || seconds <= 0) {
      setMessage("This track has no usable duration.");
      return false;
    }
    if (project.clips.length >= MAX_CLIPS) {
      setMessage("The arrangement has reached its clip limit.");
      return false;
    }
    const startMs = project.clips.reduce(
      (end, clip) => Math.max(end, clip.startMs + clip.durationMs),
      0,
    );
    const sourceDurationMs = Math.floor(seconds * 1_000);
    const durationMs = Math.min(sourceDurationMs, MAX_DURATION_MS - startMs);
    if (durationMs <= 0) {
      setMessage("The arrangement has reached ten minutes.");
      return false;
    }
    const clip: StudioClip = {
      id: `${Date.now()}-${Math.random().toString(36).slice(2)}`,
      trackId,
      title,
      sourceDurationMs,
      startMs,
      sourceOffsetMs: 0,
      durationMs,
      gain: 1,
      lane: 0,
    };
    setMessage(`Added ${title} to Studio.`);
    save({ ...project, clips: [...project.clips, clip] });
    return true;
  }

  function updateClip(
    id: string,
    changes: Partial<
      Pick<
        StudioClip,
        "startMs" | "sourceOffsetMs" | "durationMs" | "gain" | "lane"
      >
    >,
  ) {
    const clip = project.clips.find((item) => item.id === id);
    if (!clip) return;
    const next = { ...clip, ...changes };
    if (
      !Number.isSafeInteger(next.startMs) ||
      !Number.isSafeInteger(next.sourceOffsetMs) ||
      !Number.isSafeInteger(next.durationMs) ||
      next.startMs < 0 ||
      next.sourceOffsetMs < 0 ||
      next.durationMs < 1 ||
      next.startMs + next.durationMs > MAX_DURATION_MS ||
      next.sourceOffsetMs + next.durationMs > next.sourceDurationMs ||
      !Number.isFinite(next.gain) ||
      next.gain < 0 ||
      next.gain > 2 ||
      !Number.isInteger(next.lane) ||
      next.lane < 0 ||
      next.lane >= LANE_COUNT
    ) {
      setMessage(
        "The clip must fit within its source and the ten minute timeline.",
      );
      return;
    }
    setMessage("");
    save({
      ...project,
      clips: project.clips.map((item) => (item.id === id ? next : item)),
    });
  }

  return {
    project,
    message,
    setMessage,
    addTrack,
    updateClip,
    rename: (name: string) => save({ ...project, name: name.slice(0, 80) }),
    remove: (id: string) =>
      save({
        ...project,
        clips: project.clips.filter((clip) => clip.id !== id),
      }),
    toggleLane: (lane: number) =>
      save({
        ...project,
        muted: project.muted.map((muted, index) =>
          index === lane ? !muted : muted,
        ),
      }),
  };
}

export type StudioArrangementState = ReturnType<typeof useStudioArrangement>;

function TimeField({
  label,
  value,
  onChange,
}: {
  label: string;
  value: number;
  onChange: (ms: number) => void;
}) {
  return (
    <label className="studio-range-control">
      <span>{label} (s)</span>
      <input
        type="number"
        min="0"
        step="0.001"
        key={value}
        defaultValue={(value / 1_000).toFixed(3)}
        onBlur={(event) => {
          const seconds = Number(event.target.value);
          if (event.target.value.trim() && Number.isFinite(seconds))
            onChange(Math.round(seconds * 1_000));
          event.target.value = (value / 1_000).toFixed(3);
        }}
      />
    </label>
  );
}

export function StudioArrangement({
  arrangement,
}: {
  arrangement: StudioArrangementState;
}) {
  const { project } = arrangement;
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [exporting, setExporting] = useState(false);
  const selected = project.clips.find((clip) => clip.id === selectedId);
  const timelineMs = Math.max(
    30_000,
    ...project.clips.map((clip) => clip.startMs + clip.durationMs),
  );

  async function exportWav() {
    const clips = project.clips
      .filter((clip) => !project.muted[clip.lane])
      .map((clip) => ({
        trackId: clip.trackId,
        startMs: clip.startMs,
        sourceOffsetMs: clip.sourceOffsetMs,
        durationMs: clip.durationMs,
        gain: clip.gain,
      }));
    setExporting(true);
    arrangement.setMessage("Rendering arrangement…");
    try {
      const report = await invoke<ExportReport | null>("studio_export_wav", {
        clips,
      });
      arrangement.setMessage(
        report
          ? `Exported ${Math.round(report.durationMs / 1_000)} s at ${report.sampleRate} Hz${report.appliedGain < 1 ? ` · peak gain reduced to ${Math.round(report.appliedGain * 100)}%` : ""}.`
          : "Export cancelled.",
      );
    } catch (cause) {
      arrangement.setMessage(
        cause instanceof Error ? cause.message : String(cause),
      );
    } finally {
      setExporting(false);
    }
  }

  return (
    <section className="studio-arrangement" aria-label="Studio arrangement">
      <header className="studio-arrangement-heading">
        <div>
          <p className="eyebrow">STUDIO PROJECT</p>
          <h2>Arrangement</h2>
        </div>
        <button
          type="button"
          disabled={
            exporting ||
            !project.clips.some((clip) => !project.muted[clip.lane])
          }
          onClick={() => void exportWav()}
        >
          {exporting ? "Exporting…" : "Export WAV"}
        </button>
      </header>
      <label className="studio-project-name">
        Project name
        <input
          value={project.name}
          maxLength={80}
          onChange={(event) => arrangement.rename(event.target.value)}
        />
      </label>
      <p className="studio-arrangement-note">
        Add supported local tracks from Library. Arrange up to four lanes and
        ten minutes. Export produces stereo 48 kHz, 24 bit PCM.
      </p>
      {arrangement.message && <p role="status">{arrangement.message}</p>}
      <div className="studio-timeline">
        {Array.from({ length: LANE_COUNT }, (_, lane) => (
          <div className="studio-timeline-lane" key={lane}>
            <label>
              <input
                type="checkbox"
                checked={project.muted[lane]}
                onChange={() => arrangement.toggleLane(lane)}
              />{" "}
              Mute {lane + 1}
            </label>
            <div
              className={`studio-timeline-track${project.muted[lane] ? " muted" : ""}`}
            >
              {project.clips
                .filter((clip) => clip.lane === lane)
                .map((clip) => (
                  <button
                    key={clip.id}
                    type="button"
                    className={selectedId === clip.id ? "selected" : ""}
                    style={{
                      left: `${(clip.startMs / timelineMs) * 100}%`,
                      width: `${(clip.durationMs / timelineMs) * 100}%`,
                    }}
                    title={clip.title}
                    onClick={() => setSelectedId(clip.id)}
                  >
                    {clip.title}
                  </button>
                ))}
            </div>
          </div>
        ))}
      </div>
      {project.clips.length > 0 && (
        <label className="studio-project-name">
          Select clip
          <select
            value={selectedId ?? ""}
            onChange={(event) => setSelectedId(event.target.value || null)}
          >
            <option value="">Choose a clip</option>
            {project.clips.map((clip) => (
              <option key={clip.id} value={clip.id}>
                {clip.title} · Lane {clip.lane + 1} ·{" "}
                {(clip.startMs / 1_000).toFixed(3)} s
              </option>
            ))}
          </select>
        </label>
      )}
      {selected ? (
        <div className="studio-clip-editor">
          <h3>{selected.title}</h3>
          <TimeField
            label="Timeline start"
            value={selected.startMs}
            onChange={(startMs) =>
              arrangement.updateClip(selected.id, { startMs })
            }
          />
          <TimeField
            label="Source offset"
            value={selected.sourceOffsetMs}
            onChange={(sourceOffsetMs) =>
              arrangement.updateClip(selected.id, { sourceOffsetMs })
            }
          />
          <TimeField
            label="Duration"
            value={selected.durationMs}
            onChange={(durationMs) =>
              arrangement.updateClip(selected.id, { durationMs })
            }
          />
          <label className="studio-range-control">
            Lane
            <select
              value={selected.lane}
              onChange={(event) =>
                arrangement.updateClip(selected.id, {
                  lane: Number(event.target.value),
                })
              }
            >
              {Array.from({ length: LANE_COUNT }, (_, lane) => (
                <option key={lane} value={lane}>
                  {lane + 1}
                </option>
              ))}
            </select>
          </label>
          <label className="studio-range-control">
            <span>Gain</span>
            <output>{Math.round(selected.gain * 100)}%</output>
            <input
              type="range"
              min="0"
              max="2"
              step="0.01"
              value={selected.gain}
              onChange={(event) =>
                arrangement.updateClip(selected.id, {
                  gain: Number(event.target.value),
                })
              }
            />
          </label>
          <button
            type="button"
            onClick={() => {
              arrangement.remove(selected.id);
              setSelectedId(null);
            }}
          >
            Remove clip
          </button>
        </div>
      ) : (
        <p className="studio-arrangement-note">
          Select a clip to edit its position, trim, lane, and gain.
        </p>
      )}
    </section>
  );
}
