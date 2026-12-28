import { describe, expect, it } from "vitest";
import {
  AUDIO_OUTPUT_DEVICE_PREFERENCE_KEY,
  readAudioOutputDevicePreference,
  resolveAudioOutputDevicePreference,
  saveAudioOutputDevicePreference,
  type AudioOutputPreferenceStorage,
} from "./audioOutputPreference";

function createStorage(initialValue: string | null = null) {
  let value = initialValue;
  const storage: AudioOutputPreferenceStorage = {
    getItem: () => value,
    setItem: (_key, nextValue) => {
      value = nextValue;
    },
  };
  return {
    storage,
    get value() {
      return value;
    },
  };
}

describe("audio output preference", () => {
  it("reads a saved stable device identifier", () => {
    const { storage } = createStorage("device:usb-1");

    expect(readAudioOutputDevicePreference(storage)).toBe("device:usb-1");
  });

  it("treats a missing or empty preference as unset", () => {
    expect(readAudioOutputDevicePreference(createStorage().storage)).toBeNull();
    expect(
      readAudioOutputDevicePreference(createStorage("").storage),
    ).toBeNull();
  });

  it("continues with the system default when storage cannot be read", () => {
    const storage: AudioOutputPreferenceStorage = {
      getItem: () => {
        throw new Error("storage unavailable");
      },
      setItem: () => undefined,
    };

    expect(readAudioOutputDevicePreference(storage)).toBeNull();
  });

  it("restores the saved device when it is in the enumerated list", () => {
    expect(
      resolveAudioOutputDevicePreference("device:usb-1", [
        { id: "device:usb-1" },
      ]),
    ).toEqual({ deviceId: "device:usb-1", savedDeviceUnavailable: false });
  });

  it("keeps an explicitly saved system default", () => {
    expect(resolveAudioOutputDevicePreference("default", [])).toEqual({
      deviceId: "default",
      savedDeviceUnavailable: false,
    });
  });

  it("preserves a saved device when enumeration failed", () => {
    expect(
      resolveAudioOutputDevicePreference("device:usb-1", [], false),
    ).toEqual({ deviceId: "device:usb-1", savedDeviceUnavailable: false });
  });

  it("falls back to system default and reports a missing saved device", () => {
    expect(resolveAudioOutputDevicePreference("device:removed", [])).toEqual({
      deviceId: "default",
      savedDeviceUnavailable: true,
    });
  });

  it("saves a selected output device under the versioned preference key", () => {
    const state = createStorage();

    expect(saveAudioOutputDevicePreference(state.storage, "device:usb-1")).toBe(
      true,
    );
    expect(state.storage.getItem(AUDIO_OUTPUT_DEVICE_PREFERENCE_KEY)).toBe(
      "device:usb-1",
    );
    expect(state.value).toBe("device:usb-1");
  });

  it("reports when a preference cannot be saved", () => {
    const storage: AudioOutputPreferenceStorage = {
      getItem: () => null,
      setItem: () => {
        throw new Error("storage unavailable");
      },
    };

    expect(saveAudioOutputDevicePreference(storage, "device:usb-1")).toBe(
      false,
    );
    expect(saveAudioOutputDevicePreference(storage, "")).toBe(false);
  });
});
