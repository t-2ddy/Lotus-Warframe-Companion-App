const FOCUSABLE =
  'button:not([disabled]), a[href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

export type FocusTrapOptions = {
  active?: boolean;
};

export function focusTrap(node: HTMLElement, options: FocusTrapOptions = {}) {
  let active = options.active ?? true;

  const focusables = () => [...node.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((el) => el.offsetParent !== null);

  function focusInitial() {
    if (!active || node.contains(document.activeElement)) return;
    const preferred = node.querySelector<HTMLElement>("[autofocus]");
    const target = preferred && preferred.offsetParent !== null ? preferred : focusables()[0];
    target?.focus();
  }

  function onKeydown(e: KeyboardEvent) {
    if (!active || e.key !== "Tab") return;
    const items = focusables();
    if (!items.length) return;
    const first = items[0];
    const last = items[items.length - 1];
    const inside = node.contains(document.activeElement);
    if (e.shiftKey && (document.activeElement === first || !inside)) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && (document.activeElement === last || !inside)) {
      e.preventDefault();
      first.focus();
    }
  }

  window.addEventListener("keydown", onKeydown);
  queueMicrotask(focusInitial);

  return {
    update(next: FocusTrapOptions = {}) {
      const wasActive = active;
      active = next.active ?? true;
      if (!wasActive && active) queueMicrotask(focusInitial);
    },
    destroy() {
      window.removeEventListener("keydown", onKeydown);
    },
  };
}
