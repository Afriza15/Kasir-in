// Scanner HID mengetik sangat cepat lalu menekan Enter. Ketikan manusia lebih lambat.
const MAX_GAP = 100;
const MAX_AVERAGE = 50;

export function listenScanner(onScan: (code: string) => void) {
  let chars = '';
  let first = 0;
  let last = 0;
  let field: HTMLInputElement | null = null;
  let before = '';

  function onKey(e: KeyboardEvent) {
    const target = e.target instanceof HTMLInputElement ? e.target : null;
    if (target?.type === 'password') return;
    const now = performance.now();
    if (e.key === 'Enter') {
      const isScan = chars.length >= 3 && now - last <= MAX_GAP && (last - first) / (chars.length - 1) <= MAX_AVERAGE;
      const code = chars;
      chars = '';
      if (!isScan) return;
      // Cegah Enter menekan tombol atau mengirim formulir.
      e.preventDefault();
      e.stopPropagation();
      if (field?.dataset.barcode !== undefined) return;
      if (field) {
        // Bersihkan karakter hasil scan dari kolom yang sedang aktif.
        field.value = before;
        field.dispatchEvent(new Event('input', { bubbles: true }));
      }
      onScan(code);
      return;
    }
    if (e.key.length !== 1 || e.ctrlKey || e.altKey || e.metaKey) return;
    if (now - last > MAX_GAP || !chars) {
      chars = '';
      first = now;
      field = target;
      before = target?.value ?? '';
    }
    chars += e.key;
    last = now;
  }

  window.addEventListener('keydown', onKey, true);
  return () => window.removeEventListener('keydown', onKey, true);
}
