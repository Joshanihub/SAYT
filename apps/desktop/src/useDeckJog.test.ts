import { describe, expect, it, vi } from "vitest";
import { createJogPublisher, platterDelta, type JogUpdate } from "./useDeckJog";

const touch: JogUpdate = {
  generation: 3,
  gestureId: 10,
  sequence: 1,
  mode: "vinyl",
  active: true,
  offsetSeconds: 0,
  velocity: 0,
};

describe("platter gestures", () => {
  it("unwraps movement across the angle boundary in both directions", () => {
    const forward = platterDelta(Math.PI - 0.1, -Math.PI + 0.1, 20);
    const reverse = platterDelta(-Math.PI + 0.1, Math.PI - 0.1, 20);
    expect(forward.seconds).toBeGreaterThan(0);
    expect(reverse.seconds).toBeCloseTo(-forward.seconds);
    expect(reverse.velocity).toBeCloseTo(-forward.velocity);
    expect(platterDelta(0, Math.PI, 0).velocity).toBeLessThanOrEqual(8);
  });

  it("coalesces moves while preserving the final release", async () => {
    let completeFirst!: () => void;
    const first = new Promise<void>((resolve) => {
      completeFirst = resolve;
    });
    const send = vi
      .fn()
      .mockReturnValueOnce(first)
      .mockResolvedValue(undefined);
    const reportError = vi.fn();
    const publish = createJogPublisher(send, reportError);
    publish(touch);
    publish({ ...touch, sequence: 2, offsetSeconds: 0.1 });
    publish({ ...touch, sequence: 3, active: false });
    expect(send).toHaveBeenCalledTimes(1);
    completeFirst();
    await vi.waitFor(() => expect(send).toHaveBeenCalledTimes(2));
    expect(send.mock.calls[1]?.[0]).toMatchObject({
      sequence: 3,
      active: false,
    });
    expect(reportError).not.toHaveBeenCalled();
  });

  it("continues to deliver release after a failed move", async () => {
    const send = vi
      .fn()
      .mockRejectedValueOnce(new Error("busy"))
      .mockResolvedValue(undefined);
    const reportError = vi.fn();
    const publish = createJogPublisher(send, reportError);
    publish(touch);
    publish({ ...touch, sequence: 2, active: false });
    await vi.waitFor(() => expect(send).toHaveBeenCalledTimes(2));
    expect(reportError).toHaveBeenCalledOnce();
  });
});
