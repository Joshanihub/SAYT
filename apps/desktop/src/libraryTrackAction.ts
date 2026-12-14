export async function applyTrackActionResultIfSelected<Result>(
  trackId: string,
  getSelectedTrackId: () => string | null,
  runAction: () => Promise<Result>,
  applyResult: (result: Result) => void,
): Promise<boolean> {
  const result = await runAction();
  if (getSelectedTrackId() !== trackId) return false;
  applyResult(result);
  return true;
}
