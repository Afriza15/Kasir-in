import { app, t, toast, type Page } from './state.svelte';

const closers: { close: () => void; blocksScan: boolean }[] = [];
const trail: Page[] = [];
let lastBack = 0;

/** Dialog mendaftar di sini agar Back/Esc menutupnya lebih dulu. */
export function pushDialog(close: () => void, blocksScan = true) {
  const entry = { close, blocksScan };
  closers.push(entry);
  return () => {
    const i = closers.indexOf(entry);
    if (i >= 0) closers.splice(i, 1);
  };
}
export const scanBlocked = () => closers.some((c) => c.blocksScan);

export function go(page: Page) {
  if (page === app.page) return;
  if (page === 'cashier') trail.length = 0;
  else trail.push(app.page);
  app.page = page;
}

/** exit hanya diberikan di Android; di PC, Esc tidak pernah menutup aplikasi. */
export function back(exit?: () => void) {
  const top = closers[closers.length - 1];
  if (top) return top.close();
  if (app.user && app.page !== 'cashier') {
    app.page = trail.pop() ?? 'cashier';
    return;
  }
  if (!exit) return;
  if (Date.now() - lastBack < 2000) return exit();
  lastBack = Date.now();
  toast(t('pressAgain'));
}
