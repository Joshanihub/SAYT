import type { CommandDispatcher } from "./commands/commandRegistry";
import "./connect.css";

type AudioDevice = { id: string; name: string };

export function ConnectWorkspace({
  devices,
  selectedDevice,
  status,
  outputError,
  onCommand,
  onOpenBridge,
}: {
  devices: AudioDevice[];
  selectedDevice: string | null;
  status: "loading" | "loaded" | "error";
  outputError: boolean;
  onCommand: CommandDispatcher;
  onOpenBridge: () => void;
}) {
  const current = selectedDevice ?? "default";
  const listed = devices.some((device) => device.id === current);
  return (
    <section
      className="connect-workspace"
      aria-label="Device and import connections"
    >
      <header className="connect-header">
        <div>
          <p className="eyebrow">LOCAL CONNECTIONS</p>
          <h2>Connect</h2>
          <p>Manage the audio output used by the shared DJ and Studio mixer.</p>
        </div>
        <button
          type="button"
          disabled={status === "loading"}
          onClick={() =>
            onCommand({ id: "output.refreshDevices", payload: {} })
          }
        >
          Refresh devices
        </button>
      </header>
      <section className="connect-card" aria-label="Audio outputs">
        <h3>Audio outputs</h3>
        {status === "loading" && (
          <p role="status">Looking for audio outputs…</p>
        )}
        {status === "error" && (
          <p role="alert">
            The operating system device list could not be read. Refresh to try
            again.
          </p>
        )}
        {status === "loaded" && devices.length === 0 && (
          <p>
            No physical outputs were listed. Check the device connection and
            refresh.
          </p>
        )}
        {outputError && (
          <p role="alert">
            Audio output is unavailable. Select an output or retry the current
            one.
          </p>
        )}
        <ul>
          <li>
            <div>
              <strong>System default</strong>
              <small>Follow the operating system output</small>
            </div>
            <button
              type="button"
              disabled={current === "default" && !outputError}
              onClick={() =>
                onCommand({
                  id: "output.select",
                  payload: { deviceId: "default" },
                })
              }
            >
              {current === "default" && !outputError ? "Selected" : "Select"}
            </button>
          </li>
          {devices
            .filter((device) => device.id !== "default")
            .map((device) => (
              <li key={device.id}>
                <div>
                  <strong>{device.name}</strong>
                  <small>
                    {device.id === current
                      ? "Current selection"
                      : "Available output"}
                  </small>
                </div>
                <button
                  type="button"
                  disabled={device.id === current && !outputError}
                  onClick={() =>
                    onCommand({
                      id: "output.select",
                      payload: { deviceId: device.id },
                    })
                  }
                >
                  {device.id === current && !outputError
                    ? "Selected"
                    : "Select"}
                </button>
              </li>
            ))}
        </ul>
        {current !== "default" && !listed && status === "loaded" && (
          <p role="status">
            The selected output is no longer listed. Choose another output or
            refresh.
          </p>
        )}
        <button
          type="button"
          onClick={() => onCommand({ id: "output.retry", payload: {} })}
        >
          Retry current output
        </button>
      </section>
      <section className="connect-card" aria-label="Playlist imports">
        <h3>Playlist imports</h3>
        <p>
          Bridge imports local playlist exports and matches tracks to your
          Library. Live provider accounts, MIDI controllers and network
          connections are not available here.
        </p>
        <button type="button" onClick={onOpenBridge}>
          Open Playlist Bridge
        </button>
      </section>
    </section>
  );
}
