import { invoke } from "@tauri-apps/api/core";
import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type PointerEvent,
} from "react";

export type JogMode = "vinyl" | "cdj";

export type JogUpdate = {
  generation: number;
  gestureId: number;
  sequence: number;
  mode: JogMode;
  active: boolean;
  offsetSeconds: number;
  velocity: number;
};

const SECONDS_PER_TURN = 1.8;
const HEARTBEAT_MS = 50;
const MOVEMENT_TIMEOUT_MS = 40;
const MAX_VELOCITY = 8;
let lastGestureId = 0;

export function platterDelta(
  previous: number,
  next: number,
  elapsedMs: number,
) {
  const angle = Math.atan2(
    Math.sin(next - previous),
    Math.cos(next - previous),
  );
  const seconds = (angle / (2 * Math.PI)) * SECONDS_PER_TURN;
  const velocity = Math.max(
    -MAX_VELOCITY,
    Math.min(MAX_VELOCITY, seconds / Math.max(elapsedMs / 1000, 0.004)),
  );
  return { seconds, velocity };
}

// Keep one IPC request in flight and replace intermediate moves with the
// newest absolute offset. The final release is always sent after that request.
export function createJogPublisher(
  send: (update: JogUpdate) => Promise<void>,
  onError: (error: unknown) => void,
) {
  let pending: JogUpdate | null = null;
  let sending = false;
  async function flush() {
    if (sending) return;
    sending = true;
    while (pending) {
      const update = pending;
      pending = null;
      try {
        await send(update);
      } catch (error) {
        onError(error);
      }
    }
    sending = false;
  }
  return (update: JogUpdate) => {
    pending = update;
    void flush();
  };
}

type Gesture = {
  pointerId: number;
  angle: number;
  lastMove: number;
  velocity: number;
  offset: number;
  startPosition: number;
  update: JogUpdate;
  publish: ReturnType<typeof createJogPublisher>;
  timer: ReturnType<typeof setInterval>;
};

function pointerAngle(event: PointerEvent<HTMLDivElement>) {
  const bounds = event.currentTarget.getBoundingClientRect();
  return Math.atan2(
    event.clientY - (bounds.top + bounds.height / 2),
    event.clientX - (bounds.left + bounds.width / 2),
  );
}

export function useDeckJog({
  deck,
  sourceTrackId,
  generation,
  enabled,
  mode,
  position,
  duration,
  playing,
  prepareAudio,
}: {
  deck: 0 | 1;
  sourceTrackId: string | null;
  generation?: number;
  enabled: boolean;
  mode: JogMode;
  position: number;
  duration: number;
  playing: boolean;
  prepareAudio?: () => Promise<void>;
}) {
  const gesture = useRef<Gesture | null>(null);
  const [preview, setPreview] = useState<number | null>(null);
  const [error, setError] = useState("");

  const finish = useCallback((pointerId?: number) => {
    const current = gesture.current;
    if (
      !current ||
      (pointerId !== undefined && current.pointerId !== pointerId)
    )
      return;
    gesture.current = null;
    clearInterval(current.timer);
    current.publish({
      ...current.update,
      sequence: ++current.update.sequence,
      active: false,
      velocity: 0,
    });
    setPreview(null);
  }, []);

  useEffect(() => {
    const blur = () => finish();
    const visibility = () => {
      if (document.hidden) finish();
    };
    window.addEventListener("blur", blur);
    document.addEventListener("visibilitychange", visibility);
    return () => {
      window.removeEventListener("blur", blur);
      document.removeEventListener("visibilitychange", visibility);
      finish();
    };
  }, [finish, enabled, sourceTrackId, generation, mode]);

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (
      !enabled ||
      !sourceTrackId ||
      generation === undefined ||
      event.button !== 0
    )
      return;
    finish();
    event.currentTarget.setPointerCapture(event.pointerId);
    setError("");
    const gestureId = Math.max(Date.now() * 1000, lastGestureId + 1);
    lastGestureId = gestureId;
    const update: JogUpdate = {
      generation,
      gestureId,
      sequence: 1,
      mode,
      active: true,
      offsetSeconds: 0,
      velocity: 0,
    };
    const audioReady =
      mode === "vinyl" && prepareAudio ? prepareAudio() : Promise.resolve();
    const publish = createJogPublisher(
      async (value) => {
        await audioReady;
        await invoke<void>("update_deck_jog", {
          deck,
          sourceTrackId,
          update: value,
        });
      },
      (cause) => setError(String(cause)),
    );
    const timer = setInterval(() => {
      const current = gesture.current;
      if (!current || current.update.gestureId !== gestureId) return;
      current.publish({
        ...current.update,
        sequence: ++current.update.sequence,
        velocity:
          performance.now() - current.lastMove > MOVEMENT_TIMEOUT_MS
            ? 0
            : current.velocity,
      });
    }, HEARTBEAT_MS);
    gesture.current = {
      pointerId: event.pointerId,
      angle: pointerAngle(event),
      lastMove: performance.now(),
      velocity: 0,
      offset: 0,
      startPosition: position,
      update,
      publish,
      timer,
    };
    publish({ ...update });
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    const current = gesture.current;
    if (!current || current.pointerId !== event.pointerId) return;
    const now = performance.now();
    const angle = pointerAngle(event);
    const movement = platterDelta(current.angle, angle, now - current.lastMove);
    current.angle = angle;
    current.lastMove = now;
    current.velocity = movement.velocity;
    current.offset = Math.max(
      -current.startPosition,
      Math.min(
        duration - current.startPosition,
        current.offset + movement.seconds,
      ),
    );
    current.update.offsetSeconds = current.offset;
    current.update.velocity = current.velocity;
    current.update.sequence++;
    current.publish({ ...current.update });
    if (mode === "vinyl" || !playing)
      setPreview(current.startPosition + current.offset);
  };

  return {
    preview,
    error,
    onPointerDown,
    onPointerMove,
    onPointerUp: (event: PointerEvent<HTMLDivElement>) =>
      finish(event.pointerId),
    onPointerCancel: (event: PointerEvent<HTMLDivElement>) =>
      finish(event.pointerId),
    onLostPointerCapture: (event: PointerEvent<HTMLDivElement>) =>
      finish(event.pointerId),
  };
}
