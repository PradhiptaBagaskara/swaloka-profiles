export type ToastKind = "error" | "success";

export const toastStore: { current: { kind: ToastKind; text: string } | null } = $state({
  current: null,
});

let timer: ReturnType<typeof setTimeout> | undefined;

export function showToast(kind: ToastKind, text: string) {
  toastStore.current = { kind, text };
  if (timer) clearTimeout(timer);
  timer = setTimeout(() => {
    toastStore.current = null;
  }, 6000);
}
