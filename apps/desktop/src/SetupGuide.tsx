import { useEffect, useRef } from "react";
import type { WorkspaceId } from "./commands/commandRegistry";
import "./setup.css";

const SETUP_STORAGE_KEY = "sayt.setup.status.v1";

export function readSetupStatus(): "new" | "skipped" | "complete" {
  try {
    const status = window.localStorage.getItem(SETUP_STORAGE_KEY);
    return status === "skipped" || status === "complete" ? status : "new";
  } catch {
    return "new";
  }
}

export function saveSetupStatus(status: "skipped" | "complete") {
  try {
    window.localStorage.setItem(SETUP_STORAGE_KEY, status);
  } catch {
    // The current session can still use the guide when storage is unavailable.
  }
}

const STEPS: {
  title: string;
  description: string;
  action: string;
  workspace: WorkspaceId;
}[] = [
  {
    title: "Add your music",
    description:
      "Open Library to choose folders on this computer. SAYT indexes only the folders you select and leaves your audio files in place.",
    action: "Open Library",
    workspace: "library",
  },
  {
    title: "Choose your audio output",
    description:
      "Open Settings to select an available output device. Connect or enable your device first if it does not appear.",
    action: "Open audio settings",
    workspace: "settings",
  },
  {
    title: "Explore the decks",
    description:
      "Load a supported local track into either deck in Library, then use the DJ workspace for transport and mixing. Playback starts when you press Play.",
    action: "Open DJ workspace",
    workspace: "dj",
  },
];

export function SetupGuide({
  onClose,
  onFinish,
  onNavigate,
  step,
  onStepChange,
}: {
  onClose: () => void;
  onFinish: (status: "skipped" | "complete") => void;
  onNavigate: (workspace: WorkspaceId) => void;
  step: number;
  onStepChange: (step: number) => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const current = STEPS[step];
  useEffect(() => {
    const element = dialog.current;
    element?.showModal();
    return () => {
      if (element?.open) element.close();
    };
  }, []);
  return (
    <dialog
      ref={dialog}
      className="setup-guide"
      aria-labelledby="setup-title"
      onCancel={onClose}
    >
      <div className="setup-heading">
        <p className="eyebrow">
          SAYT SETUP · {step + 1} OF {STEPS.length}
        </p>
        <button type="button" onClick={onClose} aria-label="Close setup guide">
          Close
        </button>
      </div>
      <h2 id="setup-title">{current.title}</h2>
      <p>{current.description}</p>
      <button
        className="setup-action"
        type="button"
        onClick={() => {
          if (step < STEPS.length - 1) onStepChange(step + 1);
          onClose();
          onNavigate(current.workspace);
        }}
      >
        {current.action}
      </button>
      <div className="setup-actions">
        <button type="button" onClick={() => onFinish("skipped")}>
          Skip setup
        </button>
        <div>
          <button
            type="button"
            disabled={step === 0}
            onClick={() => onStepChange(step - 1)}
          >
            Back
          </button>
          <button
            type="button"
            onClick={() =>
              step === STEPS.length - 1
                ? onFinish("complete")
                : onStepChange(step + 1)
            }
          >
            {step === STEPS.length - 1 ? "Finish" : "Next"}
          </button>
        </div>
      </div>
    </dialog>
  );
}
