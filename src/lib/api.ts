import { invoke } from '@tauri-apps/api/core';

export type User = { id: number; username: string; role: 'admin' | 'seller' };
export type Named = { id: number; name: string };
export type Product = {
  id: number; name: string; barcode: string | null; price: number;
  unit_id: number; unit: string; category_ids: number[];
};
export type TrxRow = {
  id: number; created_at: number; cashier: string; method: 'cash' | 'qris';
  total: number; received: number; change: number; item_count: number;
};
export type TrxDetail = { head: TrxRow; lines: { name: string; price: number; qty: number }[] };
export type Kind = 'category' | 'unit';
export type Filter = { from: number | null; to: number | null; method: string | null; query: string };

export const api = {
  boot: () => invoke<{ needs_setup: boolean; store_name: string; user: User | null }>('boot'),
  createAdmin: (username: string, password: string) => invoke<User>('create_admin', { username, password }),
  login: (username: string, password: string, save: boolean, pin: string | null) =>
    invoke<{ user: User; token: string | null }>('login', { username, password, save, pin }),
  loginSaved: (token: string, pin: string | null) => invoke<User>('login_saved', { token, pin }),
  forgetSaved: (token: string) => invoke<void>('forget_saved', { token }),
  logout: () => invoke<void>('logout'),
  sellers: () => invoke<User[]>('list_sellers'),
  createSeller: (username: string, password: string) => invoke<User>('create_seller', { username, password }),
  resetSellerPassword: (id: number, password: string) => invoke<void>('reset_seller_password', { id, password }),
  deleteSeller: (id: number) => invoke<void>('delete_seller', { id }),
  list: (kind: Kind) => invoke<Named[]>('list_named', { kind }),
  addNamed: (kind: Kind, name: string) => invoke<number>('add_named', { kind, name }),
  deleteNamed: (kind: Kind, id: number) => invoke<void>('delete_named', { kind, id }),
  search: (query: string, category: number | null, limit: number, offset = 0) =>
    invoke<{ items: Product[]; total: number }>('search_products', { query, category, limit, offset }),
  byBarcode: (code: string) => invoke<Product | null>('product_by_barcode', { code }),
  byIds: (ids: number[]) => invoke<Product[]>('products_by_ids', { ids }),
  saveProduct: (input: {
    id: number | null; name: string; barcode: string; price: number; unit_id: number; category_ids: number[];
  }) => invoke<number>('save_product', { input }),
  deleteProduct: (id: number) => invoke<void>('delete_product', { id }),
  checkout: (lines: { product_id: number; qty: number }[], method: string, received: number, expectedTotal: number) =>
    invoke<{ id: number; total: number; received: number; change: number }>('checkout', {
      lines, method, received, expectedTotal,
    }),
  history: (filter: Filter, limit: number, offset: number) =>
    invoke<{ items: TrxRow[]; total: number }>('history', { filter, limit, offset }),
  detail: (id: number) => invoke<TrxDetail>('transaction_detail', { id }),
  setStoreName: (name: string) => invoke<void>('set_store_name', { name }),
  qris: () => invoke<string | null>('get_qris'),
  setQris: (dataUrl: string) => invoke<void>('set_qris', { dataUrl }),
  exportBackup: (password: string) => invoke<boolean>('export_backup', { password }),
  pickBackup: () => invoke<string | null>('pick_backup'),
  importBackup: (path: string, password: string) => invoke<void>('import_backup', { path, password }),
};
