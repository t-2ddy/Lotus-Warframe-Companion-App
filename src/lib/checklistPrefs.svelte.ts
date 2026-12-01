// Which Home cards are hidden (set on the Tools page). Kept in local storage, and shared as
// one state so Home and Tools agree without a reload.

export type ChecklistKind = "daily" | "weekly";
export type HomeCard = ChecklistKind | "circuit";

const KEY = "checklist.hidden";

function read(): Record<HomeCard, boolean> {
  const base = { daily: false, weekly: false, circuit: false };
  try {
    return { ...base, ...JSON.parse(localStorage.getItem(KEY) ?? "{}") };
  } catch {
    return base;
  }
}

export const checklistHidden = $state(read());

export function setChecklistHidden(kind: HomeCard, hidden: boolean) {
  checklistHidden[kind] = hidden;
  try {
    localStorage.setItem(KEY, JSON.stringify($state.snapshot(checklistHidden)));
  } catch {}
}
