import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { StagedPlaylistReview } from "./StagedPlaylistReview";

export type PendingBridgeFile = {
  id: number;
  preview: {
    fileName: string;
    sourceServer: string | null;
    playlists: number;
    entries: number;
    existingPlaylists: number;
    names: string[];
  };
};
export const describeImportError = (cause: unknown) =>
  cause instanceof Error ? cause.message : String(cause);

export function BridgeFileReview({
  provider,
  label,
  onImported,
}: {
  provider: string;
  label: string;
  onImported: () => void;
}) {
  const [pending, setPending] = useState<PendingBridgeFile | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const pendingId = useRef<number | null>(null);
  useEffect(
    () => () => {
      if (pendingId.current !== null)
        void invoke("bridge_cancel_export", { id: pendingId.current }).catch(
          () => undefined,
        );
    },
    [],
  );
  async function select() {
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const file = await invoke<PendingBridgeFile | null>(
        "bridge_preview_export",
        { provider },
      );
      if (file) {
        pendingId.current = file.id;
        setPending(file);
      }
    } catch (cause) {
      setError(describeImportError(cause));
    } finally {
      setBusy(false);
    }
  }
  async function close(confirm: boolean) {
    if (!pending) return;
    setBusy(true);
    setError("");
    try {
      if (confirm) {
        const result = await invoke<{ entries: number }>(
          "bridge_confirm_export",
          { id: pending.id },
        );
        setNotice("Imported " + result.entries + " entries into Bridge.");
        onImported();
      } else await invoke("bridge_cancel_export", { id: pending.id });
      pendingId.current = null;
      setPending(null);
    } catch (cause) {
      setError(describeImportError(cause));
    } finally {
      setBusy(false);
    }
  }
  return (
    <>
      {!pending && (
        <button type="button" disabled={busy} onClick={() => void select()}>
          {label}
        </button>
      )}
      {pending && (
        <section
          className="bridge-import-review"
          aria-label="Review playlist import"
        >
          <h3>Review {pending.preview.fileName}</h3>
          {pending.preview.sourceServer && (
            <p>Source server · {pending.preview.sourceServer}</p>
          )}
          <p>
            {pending.preview.playlists} playlists · {pending.preview.entries}{" "}
            entries
          </p>
          {pending.preview.existingPlaylists > 0 && (
            <p>Existing source playlists will be refreshed.</p>
          )}
          <StagedPlaylistReview id={pending.id} />
          <div className="bridge-row-actions">
            <button
              type="button"
              disabled={busy}
              onClick={() => void close(true)}
            >
              Confirm import to Bridge
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() => void close(false)}
            >
              Cancel
            </button>
          </div>
        </section>
      )}
      {error && (
        <p className="bridge-error" role="alert">
          {error}
        </p>
      )}
      {notice && <p role="status">{notice}</p>}
    </>
  );
}
