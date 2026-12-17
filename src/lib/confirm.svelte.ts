export interface ConfirmOptions {
  title?: string;
  message: string;
  confirmLabel?: string;
  cancelLabel?: string;
}

type PendingConfirm = {
  options: ConfirmOptions;
  resolve: (value: boolean) => void;
};

export const confirmStore: { current: PendingConfirm | null } = $state({
  current: null,
});

export function askConfirm(options: ConfirmOptions): Promise<boolean> {
  return new Promise((resolve) => {
    const previous = confirmStore.current;
    if (previous) {
      previous.resolve(false);
    }
    confirmStore.current = {
      options,
      resolve: (value: boolean) => {
        confirmStore.current = null;
        resolve(value);
      },
    };
  });
}
