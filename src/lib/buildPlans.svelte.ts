// Build Plans: the blueprints saved for planning, per account, kept in local storage. One shared
// state, so the Inventory "+" and the Build Plans panel agree without a reload.

const storageKey = (account: string) => `build-plans.${account}`;
const OPEN_KEY = "build-plans.open";

function readPaths(account: string): string[] {
  try {
    const stored: unknown = JSON.parse(localStorage.getItem(storageKey(account)) ?? "[]");
    if (Array.isArray(stored)) return [...new Set(stored.filter((path): path is string => typeof path === "string"))];
  } catch {}
  return [];
}

function readOpen(): boolean {
  try {
    return localStorage.getItem(OPEN_KEY) === "1";
  } catch {
    return false;
  }
}

export const plans = $state({
  /** The account the paths belong to; `null` until one is known. */
  account: null as string | null,
  paths: [] as string[],
  /** The last save failed (storage full or unavailable). */
  storageFailed: false,
  /** The panel is shown on the Inventory page. */
  open: readOpen(),
});

/** Switches to an account's saved plans (no-op when it's already the current one). */
export function useAccount(account: string | null) {
  if (account === plans.account) return;
  plans.account = account;
  plans.paths = account ? readPaths(account) : [];
  plans.storageFailed = false;
}

function save(paths: string[]) {
  plans.paths = paths;
  if (!plans.account) return;
  try {
    localStorage.setItem(storageKey(plans.account), JSON.stringify(paths));
    plans.storageFailed = false;
  } catch {
    plans.storageFailed = true;
  }
}

/** Adds blueprints for an account, skipping ones already saved. Returns false if saving failed. */
export function addPlans(account: string, paths: string[]): boolean {
  useAccount(account);
  save([...plans.paths, ...paths.filter((path) => !plans.paths.includes(path))]);
  return !plans.storageFailed;
}

export function removePlan(path: string) {
  save(plans.paths.filter((p) => p !== path));
}

export function setPlansOpen(open: boolean) {
  plans.open = open;
  try {
    localStorage.setItem(OPEN_KEY, open ? "1" : "0");
  } catch {}
}
