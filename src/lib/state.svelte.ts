import { api, type Product, type User } from './api';
import { id, en, type Key } from './i18n';

export type Page = 'cashier' | 'history' | 'products' | 'settings';
export type Line = { product_id: number; name: string; price: number; unit: string; qty: number; category: number };
export type Saved = { token: string; username: string; role: 'admin' | 'seller' };

// localStorage bisa gagal; aplikasi tetap jalan tanpa preferensi tersimpan.
function load<T>(key: string, fallback: T): T {
  try {
    const v = localStorage.getItem(key);
    return v ? (JSON.parse(v) as T) : fallback;
  } catch {
    return fallback;
  }
}
export function store(key: string, value: unknown) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch { /* abaikan */ }
}

export const app = $state({
  user: null as User | null,
  needsSetup: false,
  ready: false,
  storeName: '',
  page: 'cashier' as Page,
  lang: load<'id' | 'en'>('lang', 'id'),
  theme: load<'light' | 'dark'>('theme', 'light'),
  saved: load<Saved[]>('saved', []),
  cart: load<Line[]>('cart', []),
  toast: '',
  /** Barcode yang perlu dibuatkan barang baru di halaman Barang. */
  newBarcode: null as string | null,
});

export function t(key: Key, vars: Record<string, string | number> = {}): string {
  let s = (app.lang === 'en' ? en : id)[key] ?? key;
  // "satu|banyak" untuk bentuk tunggal/jamak bahasa Inggris.
  if (s.includes('|')) s = s.split('|')[vars.n === 1 ? 0 : 1];
  for (const [k, v] of Object.entries(vars)) s = s.replace(`{${k}}`, () => String(v));
  return s;
}

export function errText(e: unknown): string {
  const code = String(e);
  if (code.startsWith('internal')) return `${t('err_internal')} (${code})`;
  const key = `err_${code}` as Key;
  return key in id ? t(key) : code;
}

export const rupiah = (n: number) => 'Rp ' + n.toLocaleString('id-ID');
export const dateText = (secs: number) =>
  new Date(secs * 1000).toLocaleString(app.lang === 'en' ? 'en-GB' : 'id-ID', {
    day: '2-digit', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit',
  });

let timer: ReturnType<typeof setTimeout>;
export function toast(msg: string) {
  app.toast = msg;
  clearTimeout(timer);
  timer = setTimeout(() => (app.toast = ''), 2500);
}

export const cartTotal = () => app.cart.reduce((s, l) => s + l.price * l.qty, 0);
export const cartCount = () => app.cart.reduce((s, l) => s + l.qty, 0);
export const persistCart = () => store('cart', app.cart);

export function addToCart(p: Product) {
  const line = app.cart.find((l) => l.product_id === p.id);
  if (line) line.qty += 1;
  else app.cart.push({ product_id: p.id, name: p.name, price: p.price, unit: p.unit, qty: 1, category: p.category_ids[0] ?? 0 });
  persistCart();
}
export function changeQty(productId: number, qty: number) {
  const i = app.cart.findIndex((l) => l.product_id === productId);
  if (i < 0) return;
  if (qty <= 0) app.cart.splice(i, 1);
  else app.cart[i].qty = Math.min(Math.floor(qty), 100000);
  persistCart();
}
export function clearCart() {
  app.cart = [];
  persistCart();
}
/** Samakan keranjang dengan harga dan nama terbaru di database. */
export async function refreshCart() {
  if (!app.cart.length) return;
  const fresh = await api.byIds(app.cart.map((l) => l.product_id));
  app.cart = app.cart.flatMap((l) => {
    const p = fresh.find((x) => x.id === l.product_id);
    return p ? [{ ...l, name: p.name, price: p.price, unit: p.unit, category: p.category_ids[0] ?? 0 }] : [];
  });
  persistCart();
}

export function rememberAccount(s: Saved) {
  const old = app.saved.find((x) => x.username === s.username);
  if (old) api.forgetSaved(old.token).catch(() => {});
  app.saved = [...app.saved.filter((x) => x.username !== s.username), s];
  store('saved', app.saved);
}
export async function forgetAccount(token: string) {
  await api.forgetSaved(token).catch(() => {});
  app.saved = app.saved.filter((x) => x.token !== token);
  store('saved', app.saved);
}

export async function signOut() {
  await api.logout();
  clearCart();
  app.user = null;
  app.page = 'cashier';
}
