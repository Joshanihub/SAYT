export const AUDIO_OUTPUT_DEVICE_PREFERENCE_KEY = "sayt.audio-output-device.v1";

export type AudioOutputPreferenceStorage = Pick<Storage, "getItem" | "setItem">;

export type AudioOutputDeviceChoice = {
  id: string;
};

export type ResolvedAudioOutputPreference = {
  deviceId: string;
  savedDeviceUnavailable: boolean;
};

export function readAudioOutputDevicePreference(
  storage: AudioOutputPreferenceStorage,
): string | null {
  try {
    const deviceId = storage.getItem(AUDIO_OUTPUT_DEVICE_PREFERENCE_KEY);
    return deviceId && deviceId.length > 0 ? deviceId : null;
  } catch {
    return null;
  }
}

export function resolveAudioOutputDevicePreference(
  savedDeviceId: string | null,
  availableDevices: readonly AudioOutputDeviceChoice[],
  enumerationSucceeded = true,
): ResolvedAudioOutputPreference {
  if (savedDeviceId === "default") {
    return { deviceId: "default", savedDeviceUnavailable: false };
  }

  if (
    savedDeviceId !== null &&
    (!enumerationSucceeded ||
      availableDevices.some((device) => device.id === savedDeviceId))
  ) {
    return { deviceId: savedDeviceId, savedDeviceUnavailable: false };
  }

  return {
    deviceId: "default",
    savedDeviceUnavailable: savedDeviceId !== null && enumerationSucceeded,
  };
}

export function saveAudioOutputDevicePreference(
  storage: AudioOutputPreferenceStorage,
  deviceId: string,
): boolean {
  if (deviceId.length === 0) return false;

  try {
    storage.setItem(AUDIO_OUTPUT_DEVICE_PREFERENCE_KEY, deviceId);
    return true;
  } catch {
    return false;
  }
}
