/**
 * Format duration in milliseconds to `mm:ss` or `h:mm:ss` with optional prefix.
 */
export function formatClockMs(ms: number, prefix = ""): string {
  const clampedMs = Math.max(0, Math.floor(ms));
  const totalSeconds = Math.floor(clampedMs / 1000);
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;

  const pad = (n: number): string => String(n).padStart(2, "0");

  if (hours > 0) {
    return `${prefix}${hours}:${pad(minutes)}:${pad(seconds)}`;
  }
  return `${prefix}${pad(minutes)}:${pad(seconds)}`;
}
