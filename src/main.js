const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const store = {
  get(k, d) { try { const v = JSON.parse(localStorage.getItem('tool:' + k)); return v === null || v === undefined ? d : v; } catch (e) { return d; } },
  set(k, v) { try { localStorage.setItem('tool:' + k, JSON.stringify(v)); } catch (e) {} }
};
const fmt = (n, d = 0) => Number(n || 0).toLocaleString('vi-VN', { maximumFractionDigits: d });
const vnd = (n) => fmt(Math.round(Number(n) || 0)) + '₫';
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
let __toastTimer;
function toast(msg) {
  const t = $('#toast'); if (!t) return;
  t.textContent = msg; t.classList.add('show');
  clearTimeout(__toastTimer); __toastTimer = setTimeout(() => t.classList.remove('show'), 2200);
}
function download(name, content, type = 'text/plain') {
  const b = content instanceof Blob ? content : new Blob([content], { type: type + ';charset=utf-8' });
  const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = name; a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1500);
}
async function copy(text) {
  try { await navigator.clipboard.writeText(text); toast('Đã copy!'); }
  catch (e) { toast('Không copy tự động được — hãy bôi đen và copy thủ công'); }
}

// ---------- logic của tool ----------
const ids = ['base', 'pct', 'extra', 'target'];
function calc() {
  const base = Number($('#base').value) || 0;
  const pct = Number($('#pct').value) || 0;
  const extra = Number($('#extra').value) || 0;
  const final = Math.max(0, base * (1 - pct / 100) - extra);
  $('#final').textContent = vnd(final);
  $('#save').textContent = vnd(base - final);
  $('#off').textContent = fmt(base ? (base - final) / base * 100 : 0, 1) + '%';
  const target = Number($('#target').value) || 0;
  if (target > 0 && base > 0) {
    const need = (1 - (target + extra) / base) * 100;
    $('#reverse').textContent = need >= 0
      ? 'Để bán với giá ' + vnd(target) + ', bạn cần giảm khoảng ' + fmt(need, 1) + '% (chưa tính khoản giảm thêm).'
      : 'Giá muốn bán cao hơn giá gốc — không cần giảm!';
  } else {
    $('#reverse').textContent = 'Nhập "giá muốn bán" để biết cần giảm bao nhiêu %.';
  }
}
ids.forEach((id) => $('#' + id).addEventListener('input', calc));
$$('[data-p]').forEach((b) => b.addEventListener('click', () => { $('#pct').value = b.dataset.p; calc(); }));
calc();
